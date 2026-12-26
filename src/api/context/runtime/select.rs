use super::*;
pub(super) fn dispatch(
    repo_root: PathBuf,
    paths: RepoPaths,
    config_path: PathBuf,
    config: Option<&GraphInstallConfig>,
    selector: &RepoSelector,
    explicit_rebuild: bool,
) -> Result<RepoRuntime, String> {
    match version(selector, config) {
        Some(2) | Some(INSTALL_CONFIG_SCHEMA_VERSION) => {
            resolve_managed_runtime(repo_root, paths, config_path, config)
        }
        Some(1) => Ok(legacy::runtime(repo_root, paths, config_path, config)),
        Some(other) => Err(format!(
            "unsupported graph storage schema_version {other} in {}",
            config_path.display()
        )),
        None => resolve_direct_runtime(
            repo_root,
            paths,
            config_path,
            config,
            selector,
            explicit_rebuild,
        ),
    }
}
pub(super) fn version(selector: &RepoSelector, config: Option<&GraphInstallConfig>) -> Option<u64> {
    if selector.db_path.is_some() || selector.manifest_path.is_some() {
        None
    } else {
        config.and_then(|value| value.schema_version)
    }
}
