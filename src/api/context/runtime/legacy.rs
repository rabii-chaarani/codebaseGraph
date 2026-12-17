use super::*;
pub(super) fn runtime(
    repo_root: PathBuf,
    paths: RepoPaths,
    config_path: PathBuf,
    config: Option<&GraphInstallConfig>,
) -> RepoRuntime {
    RepoRuntime {
        repo_root,
        state_dir: paths.state_dir,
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
    }
}
