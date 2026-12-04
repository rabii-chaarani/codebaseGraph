use super::config::{read_install_config, GraphInstallConfig};
use crate::api::contracts::RepoSelector;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub(crate) struct RepoPaths {
    pub(crate) repo_name: String,
    pub(crate) state_dir: PathBuf,
    pub(crate) db_path: PathBuf,
    pub(crate) manifest_path: PathBuf,
    pub(crate) config_path: PathBuf,
}

impl RepoPaths {
    pub(crate) fn derive(repo_root: &Path) -> Self {
        let repo_name = safe_name(
            repo_root
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("repository"),
        );
        let state_dir = repo_root.join(".codebaseGraph");
        Self {
            repo_name: repo_name.clone(),
            state_dir: state_dir.clone(),
            db_path: state_dir.join(format!("{repo_name}_graph.ldb")),
            manifest_path: state_dir.join("manifest.json"),
            config_path: state_dir.join("config.json"),
        }
    }
}

/// Resolve one repository selector into the canonical repository identity used by
/// storage, coordination, source scanning, and configuration lookup.
///
/// This function deliberately only reads configuration and canonicalizes paths;
/// it does not open a graph database or acquire a lease. Callers that need a
/// runtime can safely use the returned selector as the single pinned identity.
pub(crate) fn bind_repo_selector(selector: &RepoSelector) -> Result<RepoSelector, String> {
    let explicit_root = selector
        .repo_root
        .as_deref()
        .map(canonical_repository_path)
        .transpose()?;
    let explicit_config = selector
        .config_path
        .as_deref()
        .map(canonical_config_path)
        .transpose()?;

    let (config_path, config) = if let Some(path) = explicit_config.clone() {
        (Some(path.clone()), Some(read_install_config(&path)?))
    } else if let Some(root) = explicit_root.as_deref() {
        let path = root.join(".codebaseGraph").join("config.json");
        if path.exists() {
            let path = canonical_config_path(&path)?;
            (Some(path.clone()), Some(read_install_config(&path)?))
        } else {
            (None, None)
        }
    } else {
        discover_install_config()?
    };

    let config_root = config
        .as_ref()
        .and_then(|value| value.repo_root.as_deref())
        .map(|path| canonical_config_repository_path(path, config_path.as_deref()))
        .transpose()?;

    let repo_root = if let Some(root) = explicit_root {
        if let Some(config_root) = config_root.as_ref() {
            let direct_override = selector.db_path.is_some() || selector.manifest_path.is_some();
            let managed_config = config.as_ref().is_some_and(|value| {
                value.schema_version.is_some() || value.storage_root.is_some()
            });
            if (!direct_override || managed_config) && config_root != &root {
                return Err(format!(
                    "repository root {} conflicts with install config root {} in {}",
                    root.display(),
                    config_root.display(),
                    config_path
                        .as_deref()
                        .map(Path::display)
                        .map(|value| value.to_string())
                        .unwrap_or_else(|| "selected install config".to_string())
                ));
            }
        }
        root
    } else if let Some(root) = config_root {
        root
    } else if let Some(path) = config_path.as_deref() {
        if let Some(root) = conventional_config_repository(path) {
            root?
        } else {
            discover_repository_root()?
        }
    } else {
        discover_repository_root()?
    };

    Ok(RepoSelector {
        repo_root: Some(repo_root),
        config_path,
        db_path: selector
            .db_path
            .as_deref()
            .map(resolve_selector_path)
            .transpose()?,
        manifest_path: selector
            .manifest_path
            .as_deref()
            .map(resolve_selector_path)
            .transpose()?,
    })
}

pub(crate) fn resolve_repository_root(explicit: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(path) = explicit {
        return canonical_repository_path(path);
    }
    let (config_path, config) = discover_install_config()?;
    if let Some(config) = config {
        if let Some(repo_root) = config.repo_root.as_deref() {
            return canonical_config_repository_path(repo_root, config_path.as_deref());
        }
        if let Some(config_path) = config_path {
            if let Some(root) = conventional_config_repository(&config_path) {
                return root;
            }
        }
    }
    discover_repository_root()
}

fn discover_install_config() -> Result<(Option<PathBuf>, Option<GraphInstallConfig>), String> {
    let current_dir = std::env::current_dir()
        .map_err(|error| format!("failed to read current directory: {error}"))?;
    for ancestor in current_dir.ancestors() {
        let config_path = ancestor.join(".codebaseGraph").join("config.json");
        if config_path.exists() {
            let config_path = canonical_config_path(&config_path)?;
            return Ok((
                Some(config_path.clone()),
                Some(read_install_config(&config_path)?),
            ));
        }
    }
    Ok((None, None))
}

fn discover_repository_root() -> Result<PathBuf, String> {
    let current_dir = std::env::current_dir()
        .map_err(|error| format!("failed to read current directory: {error}"))?;
    if let Some(git_root) = current_dir
        .ancestors()
        .find(|ancestor| ancestor.join(".git").exists())
    {
        return canonical_repository_path(git_root);
    }
    canonical_repository_path(&current_dir)
}

fn canonical_repository_path(path: &Path) -> Result<PathBuf, String> {
    let path = path
        .canonicalize()
        .map_err(|error| format!("failed to resolve repo root {}: {error}", path.display()))?;
    if !path.is_dir() {
        return Err(format!(
            "resolved repository root is not a directory: {}",
            path.display()
        ));
    }
    Ok(path)
}

fn conventional_config_repository(config_path: &Path) -> Option<Result<PathBuf, String>> {
    let state_dir = config_path.parent()?;
    if state_dir.file_name()?.to_str()? != ".codebaseGraph" {
        return None;
    }
    Some(canonical_repository_path(state_dir.parent()?))
}

fn canonical_config_path(path: &Path) -> Result<PathBuf, String> {
    path.canonicalize().map_err(|error| {
        format!(
            "failed to resolve install config {}: {error}",
            path.display()
        )
    })
}

fn canonical_config_repository_path(
    path: &Path,
    config_path: Option<&Path>,
) -> Result<PathBuf, String> {
    let resolved = if path.is_absolute() {
        path.to_path_buf()
    } else if let Some(config_path) = config_path {
        config_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(path)
    } else {
        std::env::current_dir()
            .map_err(|error| format!("failed to read current directory: {error}"))?
            .join(path)
    };
    canonical_repository_path(&resolved)
}

pub(super) fn resolve_config_path(path: &Path, config_path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        config_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(path)
    }
}

fn resolve_selector_path(path: &Path) -> Result<PathBuf, String> {
    // Direct-layout journal and lock names hash the destination spelling. Keep
    // that spelling stable for recovery; RepositoryIdentity canonicalizes the
    // same paths separately when it compares repository identity.
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    std::env::current_dir()
        .map(|current| current.join(path))
        .map_err(|error| format!("failed to read current directory: {error}"))
}

fn safe_name(value: &str) -> String {
    let normalized: String = value
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = normalized.trim_matches(['.', '_', '-']);
    if trimmed.is_empty() {
        "repository".to_string()
    } else {
        trimmed.to_string()
    }
}
