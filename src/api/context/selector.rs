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

mod paths;

mod bind;
mod choose;
mod conflict;
mod install;
pub(crate) use bind::bind_repo_selector;
mod canonical;
mod conventional;
mod discover;
mod override_path;
mod root;
use crate::file_names::safe_name;
use canonical::*;
use conventional::*;
use discover::*;
use override_path::*;
pub(crate) use root::resolve_repository_root;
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

#[cfg(test)]
mod tests;
