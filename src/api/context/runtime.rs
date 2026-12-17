use super::config::{read_install_config, GraphInstallConfig, INSTALL_CONFIG_SCHEMA_VERSION};
use super::selector::{bind_repo_selector, resolve_config_path, RepoPaths};
use crate::api::contracts::RepoSelector;
use crate::storage::direct::DirectStore;
use crate::storage::layout::{direct::DirectLayout, managed::ManagedLayout, RepositoryLayout};
use crate::storage::locks::WriterLease;
use crate::storage::managed::{GraphStorage, ManagedReadSnapshot, StorageMode};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub(crate) struct RepoRuntime {
    pub repo_root: PathBuf,
    pub state_dir: PathBuf,
    pub db_path: PathBuf,
    pub manifest_path: PathBuf,
    pub config_path: Option<PathBuf>,
    pub storage_mode: StorageMode,
    pub storage_root: Option<PathBuf>,
    pub active_generation: Option<String>,
    pub writable: bool,
    pub cleanup_pending: bool,
    pub pending_runs: usize,
    #[allow(dead_code)]
    pub active_read: Option<Arc<ManagedReadSnapshot>>,
    #[allow(dead_code)]
    pub direct_read: Option<Arc<WriterLease>>,
}

impl RepoRuntime {
    pub(crate) fn storage_format(&self) -> &'static str {
        match self.storage_mode {
            StorageMode::Direct => "direct",
            StorageMode::LegacyManagedV1 => "legacy_v1",
            StorageMode::ManagedV2 => "managed_v2",
        }
    }

    pub(crate) fn require_graph_write(&self) -> Result<(), String> {
        if self.legacy_schema_version().is_some() {
            return Err(format!(
                "legacy installed graph storage requires reinstall before writes; run `{}`",
                self.reinstall_command()
            ));
        }
        Ok(())
    }

    pub(crate) fn release_read_leases(&mut self) {
        self.active_read = None;
        self.direct_read = None;
    }

    pub(crate) fn legacy_schema_version(&self) -> Option<u64> {
        matches!(self.storage_mode, StorageMode::LegacyManagedV1).then_some(1)
    }

    pub(crate) fn remediation(&self) -> Option<String> {
        self.legacy_schema_version()
            .map(|_| format!("Run `{}`.", self.reinstall_command()))
    }

    fn reinstall_command(&self) -> String {
        format!(
            "codebase-graph reinstall --repo-root {}",
            self.repo_root.display()
        )
    }
}

pub(crate) fn resolve_runtime(selector: &RepoSelector) -> Result<RepoRuntime, String> {
    resolve_runtime_with_rebuild(selector, false)
}

/// An explicit full build may establish a new Direct incarnation without
/// treating retired bytes as a committed readable graph. begin_write still
/// performs actual ownership acquisition and required publication recovery.
pub(crate) fn resolve_runtime_for_rebuild(selector: &RepoSelector) -> Result<RepoRuntime, String> {
    resolve_runtime_with_rebuild(selector, true)
}

fn resolve_runtime_with_rebuild(
    selector: &RepoSelector,
    explicit_rebuild: bool,
) -> Result<RepoRuntime, String> {
    let selector = bind_repo_selector(selector)?;
    let repo_root = selector
        .repo_root
        .clone()
        .ok_or_else(|| "repository selector did not resolve a repository root".to_string())?;
    let paths = RepoPaths::derive(&repo_root);
    let config_path = selector
        .config_path
        .clone()
        .unwrap_or_else(|| paths.config_path.clone());
    let config = if config_path.exists() {
        Some(read_install_config(&config_path)?)
    } else {
        None
    };

    let schema_version = if selector.db_path.is_some() || selector.manifest_path.is_some() {
        None
    } else {
        config.as_ref().and_then(|value| value.schema_version)
    };
    match schema_version {
        Some(2) | Some(INSTALL_CONFIG_SCHEMA_VERSION) => {
            resolve_managed_runtime(repo_root, paths, config_path, config.as_ref())
        }
        Some(1) => Ok(RepoRuntime {
            repo_root: repo_root.clone(),
            state_dir: paths.state_dir.clone(),
            db_path: config
                .as_ref()
                .and_then(|value| value.database_path.as_deref())
                .map(|path| resolve_config_path(path, &config_path))
                .unwrap_or(paths.db_path),
            manifest_path: config
                .as_ref()
                .and_then(|value| value.manifest_path.as_deref())
                .map(|path| resolve_config_path(path, &config_path))
                .unwrap_or(paths.manifest_path),
            config_path: Some(config_path),
            storage_mode: StorageMode::LegacyManagedV1,
            storage_root: None,
            active_generation: None,
            writable: false,
            cleanup_pending: false,
            pending_runs: 0,
            active_read: None,
            direct_read: None,
        }),
        Some(other) => Err(format!(
            "unsupported graph storage schema_version {other} in {}",
            config_path.display()
        )),
        None => resolve_direct_runtime(
            repo_root,
            paths,
            config_path,
            config.as_ref(),
            &selector,
            explicit_rebuild,
        ),
    }
}

mod direct;
mod direct_read;
mod presence;
use direct::resolve_direct_runtime;
use direct_read::resolve_direct_read;
pub(super) use presence::direct_run_presence;
mod cleanup;
mod managed;
mod recovery;
use cleanup::managed_cleanup_controls_pending;
use managed::resolve_managed_runtime;
#[cfg(test)]
#[test]
fn direct_locations_honor_explicit_database() {
    let selector = RepoSelector {
        db_path: Some("chosen".into()),
        ..Default::default()
    };
    let paths = RepoPaths::derive(Path::new("repo"));
    let (db, manifest) = direct::locations(&selector, None, Path::new("cfg"), &paths);
    assert_eq!(db, Path::new("chosen"));
    assert_eq!(manifest, paths.manifest_path);
}

#[cfg(test)]
#[test]
fn managed_root_resolves_from_configuration() {
    let cfg = GraphInstallConfig {
        storage_root: Some("store".into()),
        ..Default::default()
    };
    assert_eq!(
        managed::root(Some(&cfg), Path::new("a/config"), Path::new("b")),
        Path::new("a/store")
    );
}
