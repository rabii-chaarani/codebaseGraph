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

mod legacy;
mod mode;
mod route;
mod select;
use route::resolve_runtime_with_rebuild;
pub(crate) fn resolve_runtime(selector: &RepoSelector) -> Result<RepoRuntime, String> {
    resolve_runtime_with_rebuild(selector, false)
}

/// An explicit full build may establish a new Direct incarnation without
/// treating retired bytes as a committed readable graph. begin_write still
/// performs actual ownership acquisition and required publication recovery.
pub(crate) fn resolve_runtime_for_rebuild(selector: &RepoSelector) -> Result<RepoRuntime, String> {
    resolve_runtime_with_rebuild(selector, true)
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
mod tests;
