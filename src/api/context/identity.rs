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

mod bound;
mod compare;
mod path;
mod prefix;
mod storage;
mod target;
pub(crate) use path::resolve_identity_path;

#[cfg(test)]
mod tests;
