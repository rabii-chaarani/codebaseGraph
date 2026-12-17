//! Deterministic OKF projection compilation.

use std::collections::{BTreeMap, BTreeSet};

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use serde_json::Value;

use crate::{
    diagnostic::Diagnostic,
    model::{
        Bundle, Citation, Concept, Directory, Heading, IndexSource, Link, LinkStatus, LogEntry,
        WikiProjection,
    },
};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CompileRequest {
    pub generated_at: String,
    pub source_revision: Option<String>,
    pub bundles: Vec<SourceBundle>,
}

impl CompileRequest {
    pub fn new(generated_at: impl Into<String>, source_revision: Option<String>) -> Self {
        Self {
            generated_at: generated_at.into(),
            source_revision,
            bundles: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SourceBundle {
    pub id: String,
    pub root_path: String,
    pub okf_version: String,
    pub title: String,
    pub source_revision: Option<String>,
    pub documents: Vec<SourceDocument>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SourceDocument {
    pub path: String,
    pub kind: SourceDocumentKind,
    pub title: Option<String>,
    pub description: Option<String>,
    pub concept_type: Option<String>,
    pub resource: Option<String>,
    pub tags: Vec<String>,
    pub timestamp: Option<String>,
    pub extensions: BTreeMap<String, Value>,
    pub body_markdown: String,
}

impl SourceDocument {
    pub fn concept(
        path: impl Into<String>,
        concept_type: impl Into<String>,
        body_markdown: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            kind: SourceDocumentKind::Concept,
            concept_type: Some(concept_type.into()),
            body_markdown: body_markdown.into(),
            ..Self::default()
        }
    }

    pub fn index(path: impl Into<String>, body_markdown: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            kind: SourceDocumentKind::Index,
            body_markdown: body_markdown.into(),
            ..Self::default()
        }
    }

    pub fn log(path: impl Into<String>, body_markdown: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            kind: SourceDocumentKind::Log,
            body_markdown: body_markdown.into(),
            ..Self::default()
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SourceDocumentKind {
    #[default]
    Concept,
    Index,
    Log,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RouteKind {
    Concept,
    Directory,
}

pub fn compile_projection(request: CompileRequest) -> WikiProjection {
    let mut projection = WikiProjection::new(request.generated_at, request.source_revision);
    projection.bundles = request.bundles.into_iter().map(compile_bundle).collect();
    projection.normalize();
    projection
}

pub fn compile_bundle(source: SourceBundle) -> Bundle {
    let SourceBundle {
        id,
        root_path,
        okf_version,
        title,
        source_revision,
        documents,
    } = source;
    let mut bundle = Bundle {
        id: id.clone(),
        root_path,
        okf_version,
        title: title.clone(),
        source_revision,
        ..Bundle::default()
    };
    let mut directories = BTreeMap::<String, DirectoryDraft>::new();
    let mut concept_links = BTreeMap::<String, Vec<ParsedLink>>::new();
    let mut concept_fragments = BTreeMap::<String, BTreeSet<String>>::new();
    let mut directory_fragments = BTreeMap::<String, BTreeSet<String>>::new();
    let mut logs = Vec::<LogSource>::new();

    directories.entry(String::new()).or_default();

    for document in documents {
        let path = normalize_source_path(&document.path);
        match document.kind {
            SourceDocumentKind::Concept => {
                let concept_id = concept_id_from_source_path(&path);
                let directory_path = parent_directory(&path);
                ensure_directory_chain(&directory_path, &mut directories);
                directories
                    .entry(directory_path)
                    .or_default()
                    .concept_ids
                    .insert(concept_id.clone());

                if bundle
                    .concepts
                    .iter()
                    .any(|concept| concept.id == concept_id)
                {
                    bundle.diagnostics.push(Diagnostic::warning(
                        "duplicate_concept_id",
                        path,
                        None,
                        format!("concept id `{concept_id}` is defined more than once"),
                    ));
                    continue;
                }

                let parsed = parse_markdown(&document.body_markdown);
                concept_fragments.insert(concept_id.clone(), parsed.fragments);
                concept_links.insert(concept_id.clone(), parsed.links);
                bundle.concepts.push(Concept {
                    id: concept_id,
                    bundle_id: id.clone(),
                    source_path: path,
                    concept_type: document
                        .concept_type
                        .unwrap_or_else(|| "concept".to_string()),
                    title: document.title,
                    description: document.description,
                    resource: document.resource,
                    tags: document.tags,
                    timestamp: document.timestamp,
                    extensions: document.extensions,
                    body_markdown: document.body_markdown,
                    headings: parsed.headings,
                    outbound_links: Vec::new(),
                    backlinks: Vec::new(),
                    citations: parsed.citations,
                });
            }
            SourceDocumentKind::Index => {
                let directory_path = reserved_document_directory(&path);
                ensure_directory_chain(&directory_path, &mut directories);
                let entry = directories.entry(directory_path).or_default();
                entry.index_source = IndexSource::Authored;
                entry.title = document.title;
                entry.description = document.description;
                entry.body_markdown = document.body_markdown;
            }
            SourceDocumentKind::Log => {
                let scope_path = reserved_document_directory(&path);
                ensure_directory_chain(&scope_path, &mut directories);
                logs.push(LogSource {
                    scope_path,
                    source_path: path,
                    body_markdown: document.body_markdown,
                });
            }
        }
    }

    add_directory_hierarchy(&mut directories);
    finalize_directories(&title, &bundle.concepts, &mut directories);
    build_directory_fragments(&directories, &mut directory_fragments);
    aggregate_logs(&mut bundle, &logs, &mut directories);
    resolve_bundle_links(
        &id,
        &mut bundle,
        &directories,
        &concept_links,
        &concept_fragments,
        &directory_fragments,
    );

    bundle.directories = directories
        .into_iter()
        .map(|(path, draft)| draft.into_directory(path))
        .collect();
    bundle.normalize();
    bundle
}

pub fn concept_route_id(bundle_id: &str, concept_id: &str) -> String {
    format!("bundle:{bundle_id}:concept:{concept_id}")
}

pub fn directory_route_id(bundle_id: &str, directory_path: &str) -> String {
    if directory_path.is_empty() {
        format!("bundle:{bundle_id}:directory:/")
    } else {
        format!("bundle:{bundle_id}:directory:{directory_path}")
    }
}

#[derive(Clone, Debug, Default)]
struct DirectoryDraft {
    title: Option<String>,
    description: Option<String>,
    index_source: IndexSource,
    body_markdown: String,
    child_directories: BTreeSet<String>,
    concept_ids: BTreeSet<String>,
    log_entries: Vec<LogEntry>,
}

impl DirectoryDraft {
    fn into_directory(self, path: String) -> Directory {
        Directory {
            path,
            title: self.title.unwrap_or_default(),
            description: self.description,
            index_source: self.index_source,
            body_markdown: self.body_markdown,
            child_directories: self.child_directories.into_iter().collect(),
            concept_ids: self.concept_ids.into_iter().collect(),
            log_entries: self.log_entries,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct ParsedMarkdown {
    headings: Vec<Heading>,
    fragments: BTreeSet<String>,
    links: Vec<ParsedLink>,
    citations: Vec<Citation>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ParsedLink {
    raw_href: String,
    fragment: Option<String>,
    context: Option<String>,
    line: Option<usize>,
}

#[derive(Clone, Debug)]
struct LogSource {
    scope_path: String,
    source_path: String,
    body_markdown: String,
}

#[derive(Clone, Debug)]
enum ResolvedTarget {
    Concept {
        concept_id: String,
        route_id: String,
    },
    Directory {
        route_id: String,
    },
}

impl ResolvedTarget {
    fn route_id(&self) -> &str {
        match self {
            Self::Concept { route_id, .. } | Self::Directory { route_id } => route_id,
        }
    }
}

#[derive(Clone, Debug)]
enum LinkResolution {
    Resolved(ResolvedTarget),
    Broken {
        target: Option<ResolvedTarget>,
        message: String,
    },
    Rejected {
        message: String,
    },
    External,
}

#[derive(Clone, Debug)]
struct LinkCapture {
    raw_href: String,
    context: String,
    line: Option<usize>,
}

fn resolve_bundle_links(
    bundle_id: &str,
    bundle: &mut Bundle,
    directories: &BTreeMap<String, DirectoryDraft>,
    parsed_links: &BTreeMap<String, Vec<ParsedLink>>,
    concept_fragments: &BTreeMap<String, BTreeSet<String>>,
    directory_fragments: &BTreeMap<String, BTreeSet<String>>,
) {
    let concept_ids = bundle
        .concepts
        .iter()
        .map(|concept| concept.id.clone())
        .collect::<BTreeSet<_>>();
    let directory_paths = directories.keys().cloned().collect::<BTreeSet<_>>();
    let mut backlinks = BTreeMap::<String, Vec<Link>>::new();
    let link_index = LinkIndex {
        bundle_id,
        concept_ids: &concept_ids,
        directory_paths: &directory_paths,
        concept_fragments,
        directory_fragments,
    };

    for concept in &mut bundle.concepts {
        let source_directory = parent_directory(&concept.source_path);
        let source_fragments = concept_fragments
            .get(&concept.id)
            .cloned()
            .unwrap_or_default();
        let concept_route = concept_route_id(bundle_id, &concept.id);

        for parsed_link in parsed_links.get(&concept.id).into_iter().flatten() {
            let resolution = resolve_link(
                &link_index,
                &concept.id,
                &source_directory,
                &source_fragments,
                parsed_link,
            );
            let (status, normalized_target_id, diagnostic) = match resolution {
                LinkResolution::Resolved(target) => {
                    if let ResolvedTarget::Concept {
                        concept_id: target_id,
                        route_id,
                    } = target.clone()
                    {
                        backlinks.entry(target_id).or_default().push(Link {
                            source_id: concept.id.clone(),
                            raw_href: parsed_link.raw_href.clone(),
                            normalized_target_id: Some(route_id.clone()),
                            fragment: parsed_link.fragment.clone(),
                            status: LinkStatus::Resolved,
                            context: parsed_link.context.clone(),
                        });
                    }
                    (
                        LinkStatus::Resolved,
                        Some(target.route_id().to_string()),
                        None,
                    )
                }
                LinkResolution::Broken { target, message } => (
                    LinkStatus::Broken,
                    target.map(|target| target.route_id().to_string()),
                    Some(Diagnostic::warning(
                        "broken_link",
                        concept.source_path.clone(),
                        parsed_link.line,
                        message,
                    )),
                ),
                LinkResolution::Rejected { message } => (
                    LinkStatus::Rejected,
                    None,
                    Some(Diagnostic::warning(
                        "rejected_link",
                        concept.source_path.clone(),
                        parsed_link.line,
                        message,
                    )),
                ),
                LinkResolution::External => (LinkStatus::External, None, None),
            };

            concept.outbound_links.push(Link {
                source_id: concept.id.clone(),
                raw_href: parsed_link.raw_href.clone(),
                normalized_target_id,
                fragment: parsed_link.fragment.clone(),
                status,
                context: parsed_link.context.clone(),
            });

            if let Some(diagnostic) = diagnostic {
                bundle.diagnostics.push(diagnostic);
            }
        }

        concept.outbound_links.sort();
        concept.outbound_links.dedup();
        if concept.id == concept_route {
            unreachable!("concept route ids are always namespaced");
        }
    }

    for concept in &mut bundle.concepts {
        concept.backlinks = backlinks.remove(&concept.id).unwrap_or_default();
        concept.backlinks.sort();
        concept.backlinks.dedup();
    }
}

struct LinkIndex<'a> {
    bundle_id: &'a str,
    concept_ids: &'a BTreeSet<String>,
    directory_paths: &'a BTreeSet<String>,
    concept_fragments: &'a BTreeMap<String, BTreeSet<String>>,
    directory_fragments: &'a BTreeMap<String, BTreeSet<String>>,
}

fn resolve_link(
    index: &LinkIndex<'_>,
    current_concept_id: &str,
    source_directory: &str,
    source_fragments: &BTreeSet<String>,
    link: &ParsedLink,
) -> LinkResolution {
    let href = link.raw_href.trim();
    if href.is_empty() {
        return LinkResolution::Rejected {
            message: "link target is empty".to_string(),
        };
    }

    if href.starts_with("//") {
        return LinkResolution::External;
    }

    if let Some(scheme) = link_scheme(href) {
        return if is_safe_external_scheme(scheme) {
            LinkResolution::External
        } else {
            LinkResolution::Rejected {
                message: format!("link `{href}` uses rejected scheme `{scheme}`"),
            }
        };
    }

    let (path_part, fragment) = split_fragment(href);
    let normalized_fragment = fragment
        .filter(|fragment| !fragment.is_empty())
        .map(slugify_fragment);
    let target = if path_part.is_empty() {
        ResolvedTarget::Concept {
            concept_id: current_concept_id.to_string(),
            route_id: concept_route_id(index.bundle_id, current_concept_id),
        }
    } else {
        match resolve_target_path(
            index.bundle_id,
            source_directory,
            &path_part,
            index.concept_ids,
            index.directory_paths,
        ) {
            Ok(target) => target,
            Err(ResolvePathError::Traversal) => {
                return LinkResolution::Rejected {
                    message: format!("link `{href}` escapes the bundle root"),
                };
            }
            Err(ResolvePathError::Broken { target, message }) => {
                return LinkResolution::Broken { target, message };
            }
        }
    };

    if let Some(fragment) = normalized_fragment.clone() {
        let found = match &target {
            ResolvedTarget::Concept { concept_id, .. } => index
                .concept_fragments
                .get(concept_id)
                .map(|fragments| fragments.contains(&fragment))
                .unwrap_or_else(|| source_fragments.contains(&fragment)),
            ResolvedTarget::Directory { route_id } => directory_path_from_route(route_id)
                .and_then(|path| index.directory_fragments.get(path))
                .map(|fragments| fragments.contains(&fragment))
                .unwrap_or(false),
        };

        if !found {
            return LinkResolution::Broken {
                target: Some(target),
                message: format!("link `{href}` points to missing fragment `{fragment}`"),
            };
        }
    }

    LinkResolution::Resolved(target)
}

fn resolve_target_path(
    bundle_id: &str,
    source_directory: &str,
    raw_path: &str,
    concept_ids: &BTreeSet<String>,
    directory_paths: &BTreeSet<String>,
) -> Result<ResolvedTarget, ResolvePathError> {
    let is_absolute = raw_path.starts_with('/');
    let has_trailing_slash = raw_path.ends_with('/');
    let base_directory = if is_absolute { "" } else { source_directory };
    let normalized = normalize_link_path(base_directory, raw_path)?;

    if normalized.is_empty() {
        return Ok(ResolvedTarget::Directory {
            route_id: directory_route_id(bundle_id, ""),
        });
    }

    if normalized.ends_with("/index.md") || normalized == "index.md" {
        let directory_path = reserved_document_directory(&normalized);
        return Ok(ResolvedTarget::Directory {
            route_id: directory_route_id(bundle_id, &directory_path),
        });
    }

    if normalized.ends_with("/log.md") || normalized == "log.md" {
        let directory_path = reserved_document_directory(&normalized);
        return Ok(ResolvedTarget::Directory {
            route_id: directory_route_id(bundle_id, &directory_path),
        });
    }

    if let Some(concept_id) = normalized.strip_suffix(".md") {
        return if concept_ids.contains(concept_id) {
            Ok(ResolvedTarget::Concept {
                concept_id: concept_id.to_string(),
                route_id: concept_route_id(bundle_id, concept_id),
            })
        } else {
            Err(ResolvePathError::Broken {
                target: Some(ResolvedTarget::Concept {
                    concept_id: concept_id.to_string(),
                    route_id: concept_route_id(bundle_id, concept_id),
                }),
                message: format!("link `{raw_path}` points to missing concept `{concept_id}`"),
            })
        };
    }

    if concept_ids.contains(&normalized) {
        return Ok(ResolvedTarget::Concept {
            concept_id: normalized.clone(),
            route_id: concept_route_id(bundle_id, &normalized),
        });
    }

    if directory_paths.contains(&normalized) || has_trailing_slash {
        return if directory_paths.contains(&normalized) {
            Ok(ResolvedTarget::Directory {
                route_id: directory_route_id(bundle_id, &normalized),
            })
        } else {
            Err(ResolvePathError::Broken {
                target: Some(ResolvedTarget::Directory {
                    route_id: directory_route_id(bundle_id, &normalized),
                }),
                message: format!("link `{raw_path}` points to missing directory `{normalized}`"),
            })
        };
    }

    Err(ResolvePathError::Broken {
        target: Some(ResolvedTarget::Concept {
            concept_id: normalized.clone(),
            route_id: concept_route_id(bundle_id, &normalized),
        }),
        message: format!("link `{raw_path}` points to missing target `{normalized}`"),
    })
}

#[derive(Clone, Debug)]
enum ResolvePathError {
    Traversal,
    Broken {
        target: Option<ResolvedTarget>,
        message: String,
    },
}

#[derive(Default)]
struct Capture {
    parsed: ParsedMarkdown,
    counts: BTreeMap<String, usize>,
    heading: Option<(u8, String)>,
    link: Option<LinkCapture>,
}
mod tree;
use tree::*;
mod titles;
use titles::*;
mod paths;
use paths::*;
mod targets;
use targets::*;
mod slug;
use slug::*;
mod context;
use context::*;
mod levels;
use levels::*;
mod schemes;
use schemes::*;
mod dates;
use dates::*;
mod routes;
use routes::*;
mod directories;
use directories::*;
mod logs;
use logs::*;
mod directory_body;
use directory_body::*;
mod concept_list;
use concept_list::*;
mod list;
use list::*;
mod markers;
use markers::*;
mod heading_line;
use heading_line::*;
mod hrefs;
use hrefs::*;
mod markdown;
use markdown::*;
mod capture;
mod citations;
use citations::*;
mod log_entries;
use log_entries::*;
mod log_fields;
use log_fields::*;
#[cfg(test)]
mod tests;
