use super::config::{read_install_config, INSTALL_CONFIG_SCHEMA_VERSION};
use super::selector::{bind_repo_selector, resolve_config_path, RepoPaths};
use crate::api::contracts::RepoSelector;
use crate::storage::layout::RepositoryLayout;
use std::path::{Component, Path, PathBuf};

/// The repository paths that must remain stable for the lifetime of a
/// coordinator. Configuration settings may be reloaded, but changing this
/// tuple requires restarting the coordinator so its locks and refresh worker
/// cannot be split across two graph installations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RepositoryIdentity {
    pub(crate) repo_root: PathBuf,
    pub(crate) config_path: Option<PathBuf>,
    pub(crate) storage_root: Option<PathBuf>,
    direct_db_path: Option<PathBuf>,
    direct_manifest_path: Option<PathBuf>,
    explicit_db_path: bool,
    explicit_manifest_path: bool,
}

impl RepositoryIdentity {
    pub(crate) fn capture(selector: &RepoSelector) -> Result<Self, String> {
        let selector = bind_repo_selector(selector)?;
        Self::capture_bound(&selector)
    }

    pub(crate) fn maintenance_target(
        &self,
        memory: &crate::storage::maintenance::collection::budget::CleanupMemory,
    ) -> Result<
        crate::storage::maintenance::AccountedMaintenanceTarget,
        crate::storage::maintenance::collection::budget::ResourceLimit,
    > {
        // RepoPaths creates temporary default paths; reserve before any clone
        // or join, including Vec growth, and hold until all temporaries drop.
        let scratch_bytes = self
            .repo_root
            .as_os_str()
            .len()
            .checked_add(512)
            .and_then(|bytes| bytes.checked_mul(16))
            .ok_or(
                crate::storage::maintenance::collection::budget::ResourceLimit::ArithmeticOverflow,
            )?;
        let _scratch = memory.reserve(scratch_bytes)?;
        let paths = RepoPaths::derive(&self.repo_root);
        let direct_selected =
            self.explicit_db_path || self.explicit_manifest_path || self.storage_root.is_none();
        crate::storage::maintenance::AccountedMaintenanceTarget::from_paths(
            &self.repo_root,
            &paths.state_dir,
            (!direct_selected)
                .then_some(self.storage_root.as_deref())
                .flatten(),
            direct_selected.then_some((
                self.direct_db_path.as_deref().unwrap_or(&paths.db_path),
                self.direct_manifest_path
                    .as_deref()
                    .unwrap_or(&paths.manifest_path),
            )),
            self.config_path.as_deref(),
            memory,
        )
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        let current_selector = bind_repo_selector(&RepoSelector {
            repo_root: Some(self.repo_root.clone()),
            config_path: self.config_path.clone(),
            db_path: self
                .explicit_db_path
                .then(|| self.direct_db_path.clone())
                .flatten(),
            manifest_path: self
                .explicit_manifest_path
                .then(|| self.direct_manifest_path.clone())
                .flatten(),
        })?;
        let current = Self::capture_bound(&current_selector)?;
        if current == *self {
            return Ok(());
        }
        if current.repo_root != self.repo_root {
            return Err(format!(
                "repository root changed; expected {}, current {}",
                self.repo_root.display(),
                current.repo_root.display()
            ));
        }
        if current.storage_root != self.storage_root {
            return Err(format!(
                "repository storage root changed; expected {}, current {}",
                self.storage_root
                    .as_deref()
                    .map(Path::display)
                    .map(|value| value.to_string())
                    .unwrap_or_else(|| "none".to_string()),
                current
                    .storage_root
                    .as_deref()
                    .map(Path::display)
                    .map(|value| value.to_string())
                    .unwrap_or_else(|| "none".to_string())
            ));
        }
        Err(format!(
            "repository identity changed; restart the coordinator (expected config {}, current config {})",
            self.config_path
                .as_deref()
                .map(Path::display)
                .map(|value| value.to_string())
                .unwrap_or_else(|| "none".to_string()),
            current
                .config_path
                .as_deref()
                .map(Path::display)
                .map(|value| value.to_string())
                .unwrap_or_else(|| "none".to_string())
        ))
    }

    fn capture_bound(selector: &RepoSelector) -> Result<Self, String> {
        let repo_root = selector
            .repo_root
            .clone()
            .ok_or_else(|| "repository selector did not resolve a repository root".to_string())?;
        let config_path = selector.config_path.clone();
        let config = config_path
            .as_deref()
            .map(read_install_config)
            .transpose()?;
        let storage_root = config.as_ref().and_then(|value| {
            if matches!(
                value.schema_version,
                Some(2) | Some(INSTALL_CONFIG_SCHEMA_VERSION)
            ) {
                let configured = config_path.as_deref().and_then(|config_path| {
                    value
                        .storage_root
                        .as_deref()
                        .map(|path| resolve_config_path(path, config_path))
                });
                Some(configured.unwrap_or_else(|| {
                    RepositoryLayout::new(&RepoPaths::derive(&repo_root).state_dir)
                        .managed()
                        .storage_root()
                        .to_path_buf()
                }))
            } else {
                None
            }
        });
        let direct_db_path = selector
            .db_path
            .as_deref()
            .or_else(|| {
                config
                    .as_ref()
                    .and_then(|value| value.database_path.as_deref())
            })
            .map(|path| {
                config_path
                    .as_deref()
                    .map(|config_path| resolve_config_path(path, config_path))
                    .unwrap_or_else(|| path.to_path_buf())
            });
        let direct_manifest_path = selector
            .manifest_path
            .as_deref()
            .or_else(|| {
                config
                    .as_ref()
                    .and_then(|value| value.manifest_path.as_deref())
            })
            .map(|path| {
                config_path
                    .as_deref()
                    .map(|config_path| resolve_config_path(path, config_path))
                    .unwrap_or_else(|| path.to_path_buf())
            });
        Ok(Self {
            repo_root,
            config_path,
            storage_root: storage_root
                .map(|path| resolve_identity_path(&path, None))
                .transpose()?,
            direct_db_path,
            direct_manifest_path,
            explicit_db_path: selector.db_path.is_some(),
            explicit_manifest_path: selector.manifest_path.is_some(),
        })
    }
}

pub(crate) fn resolve_identity_path(
    path: &Path,
    config_path: Option<&Path>,
) -> Result<PathBuf, String> {
    let path = config_path
        .map(|config_path| resolve_config_path(path, config_path))
        .unwrap_or_else(|| path.to_path_buf());
    let absolute = if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .map_err(|error| format!("failed to read current directory: {error}"))?
            .join(path)
    };
    let mut existing = PathBuf::new();
    let mut unresolved = Vec::new();
    let mut peeling = false;
    for component in absolute.components() {
        if peeling {
            unresolved.push(component);
            continue;
        }
        match component {
            Component::Prefix(prefix) => existing.push(prefix.as_os_str()),
            Component::RootDir => existing.push(Path::new(std::path::MAIN_SEPARATOR_STR)),
            Component::CurDir => {}
            Component::Normal(_) | Component::ParentDir => {
                let mut candidate = existing.clone();
                candidate.push(component.as_os_str());
                if candidate.exists() {
                    existing = candidate;
                } else {
                    peeling = true;
                    unresolved.push(component);
                }
            }
        }
    }
    let mut normalized = existing.canonicalize().map_err(|error| {
        format!(
            "failed to resolve repository identity path {}: {error}",
            existing.display()
        )
    })?;
    for component in unresolved {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                let _ = normalized.pop();
            }
            Component::Normal(name) => normalized.push(name),
            Component::Prefix(_) | Component::RootDir => {}
        }
    }
    Ok(normalized)
}
