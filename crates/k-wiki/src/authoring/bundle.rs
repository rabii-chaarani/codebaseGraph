use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
    sync::RwLock,
};

use yaml_serde::Value as YamlValue;

use super::{
    page::{
        CreateBundleRequest, CreateBundleResult, CreatePageRequest, CreatePageResult,
        PageFrontmatter, PopulatePageRequest, PopulatePageResult,
    },
    write::{
        content_hash, parse_document, render_document, write_atomically, AuthoringError,
        AuthoringValidator, RefreshEvent, RefreshNotifier, RefreshOperation, ValidationTarget,
        ValidationTargetKind,
    },
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepositoryRoot {
    pub id: String,
    pub root_path: PathBuf,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BundleRoot {
    pub id: String,
    pub repository_id: String,
    pub root_path: PathBuf,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AuthoringConfig {
    pub repositories: Vec<RepositoryRoot>,
    pub bundles: Vec<BundleRoot>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ResolvedRepositoryRoot {
    id: String,
    root_path: PathBuf,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ResolvedBundleRoot {
    id: String,
    repository_id: String,
    root_path: PathBuf,
    bundle_path: String,
}

#[derive(Debug)]
pub struct AuthoringService<V, R> {
    repositories: BTreeMap<String, ResolvedRepositoryRoot>,
    bundles: RwLock<BTreeMap<String, ResolvedBundleRoot>>,
    validator: V,
    refresh_notifier: R,
}

impl<V, R> AuthoringService<V, R>
where
    V: AuthoringValidator,
    R: RefreshNotifier,
{
    pub fn new(
        config: AuthoringConfig,
        validator: V,
        refresh_notifier: R,
    ) -> Result<Self, AuthoringError> {
        let repositories = resolve_repositories(config.repositories)?;
        let bundles = resolve_bundles(&repositories, config.bundles)?;
        Ok(Self {
            repositories,
            bundles: RwLock::new(bundles),
            validator,
            refresh_notifier,
        })
    }

    pub fn create_bundle(
        &self,
        request: CreateBundleRequest,
    ) -> Result<CreateBundleResult, AuthoringError> {
        let repository = self.repository(&request.repository_id)?;
        if request.bundle_id.trim().is_empty() {
            return Err(AuthoringError::invalid_request(
                "bundle_id must not be blank",
            ));
        }
        if request.okf_version.trim().is_empty() {
            return Err(AuthoringError::invalid_request(
                "okf_version must not be blank",
            ));
        }

        {
            let bundles = self
                .bundles
                .read()
                .map_err(|_| AuthoringError::invalid_request("bundle registry is poisoned"))?;
            if bundles.contains_key(&request.bundle_id) {
                return Err(AuthoringError::bundle_exists(&request.bundle_id));
            }
        }

        let bundle_path = normalize_directory_path(&request.bundle_path)?;
        let target_root = resolve_path_within_root(&repository.root_path, &bundle_path, false)?;
        if target_root.exists() {
            return Err(AuthoringError::bundle_exists(&bundle_path));
        }

        let index_frontmatter = bundle_frontmatter(&request);
        let index_content = render_document(
            &index_frontmatter,
            request.body_markdown.as_deref().unwrap_or_default(),
        )?;
        let index_path = target_root.join("index.md");

        self.validator.validate(ValidationTarget {
            kind: ValidationTargetKind::BundleIndex,
            bundle_id: &request.bundle_id,
            source_path: "index.md",
            content: &index_content,
        })?;

        fs::create_dir_all(&target_root)
            .map_err(|error| AuthoringError::io("create bundle directory", &bundle_path, error))?;

        let hash = write_atomically(&index_path, &index_content)?;
        let configured_bundle = ResolvedBundleRoot {
            id: request.bundle_id.clone(),
            repository_id: request.repository_id.clone(),
            root_path: canonicalize_existing_directory(&target_root, &bundle_path)?,
            bundle_path: bundle_path.clone(),
        };
        self.bundles
            .write()
            .map_err(|_| AuthoringError::invalid_request("bundle registry is poisoned"))?
            .insert(configured_bundle.id.clone(), configured_bundle);

        self.refresh_notifier.notify(&RefreshEvent {
            operation: RefreshOperation::BundleCreated,
            bundle_id: request.bundle_id.clone(),
            source_path: "index.md".into(),
        });

        Ok(CreateBundleResult {
            bundle_id: request.bundle_id,
            repository_id: request.repository_id,
            bundle_path,
            index_path: "index.md".into(),
            content_hash: hash,
        })
    }

    pub fn create_page(
        &self,
        request: CreatePageRequest,
    ) -> Result<CreatePageResult, AuthoringError> {
        let bundle = self.bundle(&request.bundle_id)?;
        let resolved = resolve_page_target(&bundle.root_path, &request.page_path)?;
        if resolved.absolute_path.exists() {
            return Err(AuthoringError::concept_exists(&resolved.display_path));
        }

        let body = request
            .body_markdown
            .unwrap_or_else(|| default_page_body(request.title.as_deref(), &resolved.display_path));
        let frontmatter = PageFrontmatter {
            concept_type: request.concept_type,
            title: request.title,
            description: request.description,
            resource: request.resource,
            tags: request.tags,
            timestamp: request.timestamp,
            extensions: request.extensions,
        };
        let content =
            render_document(&serialize_frontmatter(frontmatter, BTreeMap::new())?, &body)?;

        self.validator.validate(ValidationTarget {
            kind: ValidationTargetKind::ConceptPage,
            bundle_id: &bundle.id,
            source_path: &resolved.display_path,
            content: &content,
        })?;

        let hash = write_atomically(&resolved.absolute_path, &content)?;
        self.refresh_notifier.notify(&RefreshEvent {
            operation: RefreshOperation::PageCreated,
            bundle_id: bundle.id.clone(),
            source_path: resolved.display_path.clone(),
        });

        Ok(CreatePageResult {
            bundle_id: bundle.id,
            source_path: resolved.display_path,
            content_hash: hash,
        })
    }

    pub fn populate_page(
        &self,
        request: PopulatePageRequest,
    ) -> Result<PopulatePageResult, AuthoringError> {
        let bundle = self.bundle(&request.bundle_id)?;
        let resolved = resolve_page_target(&bundle.root_path, &request.page_path)?;
        if !resolved.absolute_path.exists() {
            return Err(AuthoringError::concept_not_found(&resolved.display_path));
        }

        let metadata = fs::symlink_metadata(&resolved.absolute_path).map_err(|error| {
            AuthoringError::io("inspect existing concept", &resolved.display_path, error)
        })?;
        if metadata.file_type().is_symlink() {
            return Err(AuthoringError::path_outside_repository(
                &resolved.display_path,
            ));
        }

        let existing = fs::read_to_string(&resolved.absolute_path)
            .map_err(|error| AuthoringError::io("read concept", &resolved.display_path, error))?;
        let existing_hash = content_hash(existing.as_bytes());
        if let Some(expected) = request.expected_content_hash.as_deref() {
            if expected != existing_hash {
                return Err(AuthoringError::write_conflict(&resolved.display_path));
            }
        }

        let parsed = parse_document(&existing)?;
        let content = render_document(
            &serialize_frontmatter(request.frontmatter, parsed.frontmatter)?,
            &request.body_markdown,
        )?;

        self.validator.validate(ValidationTarget {
            kind: ValidationTargetKind::ConceptPage,
            bundle_id: &bundle.id,
            source_path: &resolved.display_path,
            content: &content,
        })?;

        let hash = write_atomically(&resolved.absolute_path, &content)?;
        self.refresh_notifier.notify(&RefreshEvent {
            operation: RefreshOperation::PagePopulated,
            bundle_id: bundle.id.clone(),
            source_path: resolved.display_path.clone(),
        });

        Ok(PopulatePageResult {
            bundle_id: bundle.id,
            source_path: resolved.display_path,
            content_hash: hash,
        })
    }

    fn repository(&self, repository_id: &str) -> Result<ResolvedRepositoryRoot, AuthoringError> {
        self.repositories
            .get(repository_id)
            .cloned()
            .ok_or_else(|| {
                AuthoringError::invalid_request(format!(
                    "repository `{repository_id}` is not configured"
                ))
            })
    }

    fn bundle(&self, bundle_id: &str) -> Result<ResolvedBundleRoot, AuthoringError> {
        self.bundles
            .read()
            .map_err(|_| AuthoringError::invalid_request("bundle registry is poisoned"))?
            .get(bundle_id)
            .cloned()
            .ok_or_else(|| AuthoringError::bundle_not_found(bundle_id))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ResolvedPageTarget {
    absolute_path: PathBuf,
    display_path: String,
}

mod containment;
mod directory;
mod names;
mod repositories;
mod roots;
mod segments;
mod symlink;
mod target;
use containment::resolve_path_within_root;
use directory::canonicalize_existing_directory;
use repositories::resolve_repositories;
use roots::resolve_bundles;
use segments::normalize_directory_path;
use target::resolve_page_target;
fn bundle_frontmatter(request: &CreateBundleRequest) -> BTreeMap<String, YamlValue> {
    let mut frontmatter = BTreeMap::new();
    frontmatter.insert(
        "okf_version".into(),
        YamlValue::String(request.okf_version.clone()),
    );
    if let Some(title) = request
        .title
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        frontmatter.insert("title".into(), YamlValue::String(title.clone()));
    }
    frontmatter
}

fn serialize_frontmatter(
    frontmatter: PageFrontmatter,
    existing: BTreeMap<String, YamlValue>,
) -> Result<BTreeMap<String, YamlValue>, AuthoringError> {
    if frontmatter.concept_type.trim().is_empty() {
        return Err(AuthoringError::invalid_frontmatter(
            "frontmatter `type` must not be blank",
        ));
    }

    let mut merged = BTreeMap::new();
    let known_keys: BTreeSet<&str> = BTreeSet::from([
        "type",
        "title",
        "description",
        "resource",
        "tags",
        "timestamp",
    ]);

    for (key, value) in existing {
        if !known_keys.contains(key.as_str()) {
            merged.insert(key, value);
        }
    }

    for (key, value) in frontmatter.extensions {
        merged.insert(key, value);
    }

    merged.insert("type".into(), YamlValue::String(frontmatter.concept_type));
    if let Some(title) = frontmatter.title.filter(|value| !value.trim().is_empty()) {
        merged.insert("title".into(), YamlValue::String(title));
    }
    if let Some(description) = frontmatter
        .description
        .filter(|value| !value.trim().is_empty())
    {
        merged.insert("description".into(), YamlValue::String(description));
    }
    if let Some(resource) = frontmatter
        .resource
        .filter(|value| !value.trim().is_empty())
    {
        merged.insert("resource".into(), YamlValue::String(resource));
    }
    if !frontmatter.tags.is_empty() {
        merged.insert(
            "tags".into(),
            YamlValue::Sequence(
                frontmatter
                    .tags
                    .into_iter()
                    .map(YamlValue::String)
                    .collect(),
            ),
        );
    }
    if let Some(timestamp) = frontmatter
        .timestamp
        .filter(|value| !value.trim().is_empty())
    {
        merged.insert("timestamp".into(), YamlValue::String(timestamp));
    }
    Ok(merged)
}

fn default_page_body(title: Option<&str>, path: &str) -> String {
    let heading = title
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| default_title_from_path(path));
    format!("# {heading}\n")
}

fn default_title_from_path(path: &str) -> String {
    let stem = Path::new(path)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or(path);
    stem.split(['-', '_'])
        .filter(|segment| !segment.is_empty())
        .map(|segment| {
            let mut chars = segment.chars();
            let Some(first) = chars.next() else {
                return String::new();
            };
            let mut normalized = first.to_uppercase().collect::<String>();
            normalized.push_str(chars.as_str());
            normalized
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests;
