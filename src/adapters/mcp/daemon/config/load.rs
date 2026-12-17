use super::super::identity::absolutize;
use super::*;
use crate::api::{
    context::{bind_repo_selector, read_install_config, GraphInstallConfig},
    RepoSelector,
};
pub(super) fn load(config_path: &Path) -> Result<(PathBuf, PathBuf, GraphInstallConfig), String> {
    let supplied_config_path = absolutize(config_path);
    let bound = bind_repo_selector(&RepoSelector {
        repo_root: None,
        config_path: Some(supplied_config_path),
        db_path: None,
        manifest_path: None,
    })?;
    let config_path = bound
        .config_path
        .ok_or_else(|| "daemon selector did not resolve an install config".to_string())?;
    let config = read_install_config(&config_path)?;
    let repo_root = bound
        .repo_root
        .ok_or_else(|| "daemon repository selector did not resolve a root".to_string())?;
    Ok((config_path, repo_root, config))
}
