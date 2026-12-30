use super::*;
pub(super) fn resolve_direct_runtime(
    repo_root: PathBuf,
    paths: RepoPaths,
    config_path: PathBuf,
    config: Option<&GraphInstallConfig>,
    selector: &RepoSelector,
    explicit_rebuild: bool,
) -> Result<RepoRuntime, String> {
    let (db_path, manifest_path) = locations(selector, config, &config_path, &paths);
    let direct_read = (!explicit_rebuild && !crate::api::syntax_v6())
        .then(|| resolve_direct_read(&db_path, &manifest_path))
        .transpose()?
        .flatten();
    let (cleanup_pending, pending_runs) = pending(&paths.state_dir, &db_path, &manifest_path);
    Ok(RepoRuntime {
        repo_root,
        state_dir: paths.state_dir,
        db_path,
        manifest_path,
        config_path: config_path.exists().then_some(config_path),
        storage_mode: StorageMode::Direct,
        storage_root: None,
        active_generation: None,
        writable: true,
        cleanup_pending,
        pending_runs,
        active_read: None,
        direct_read,
    })
}

pub(super) fn locations(
    selector: &RepoSelector,
    config: Option<&GraphInstallConfig>,
    config_path: &Path,
    paths: &RepoPaths,
) -> (PathBuf, PathBuf) {
    let db_path = selector
        .db_path
        .clone()
        .or_else(|| {
            config
                .and_then(|value| value.database_path.as_deref())
                .map(|path| resolve_config_path(path, config_path))
        })
        .unwrap_or_else(|| paths.db_path.clone());
    let manifest_path = selector
        .manifest_path
        .clone()
        .or_else(|| {
            config
                .and_then(|value| value.manifest_path.as_deref())
                .map(|path| resolve_config_path(path, config_path))
        })
        .unwrap_or_else(|| paths.manifest_path.clone());
    (db_path, manifest_path)
}
fn pending(state_dir: &Path, db_path: &Path, manifest_path: &Path) -> (bool, usize) {
    let (run_cleanup_pending, pending_runs) = direct_run_presence(state_dir);
    let candidate_cleanup_pending = DirectStore::new(DirectLayout::new(db_path, manifest_path))
        .map(|store| store.candidate_cleanup_pending())
        .unwrap_or(true);
    (
        run_cleanup_pending || candidate_cleanup_pending,
        pending_runs,
    )
}
