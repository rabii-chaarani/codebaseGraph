use super::*;
pub(super) fn resolve_managed_runtime(
    repo_root: PathBuf,
    paths: RepoPaths,
    config_path: PathBuf,
    config: Option<&GraphInstallConfig>,
) -> Result<RepoRuntime, String> {
    let storage_root = root(config, &config_path, &paths.state_dir);
    if crate::api::syntax_v6() {
        validate_storage(&storage_root)?;
        return Ok(build(
            repo_root,
            paths,
            config_path,
            storage_root,
            None,
            false,
            0,
        ));
    }
    let (snapshot, cleanup_pending, pending_runs) = status(&storage_root)?;
    Ok(build(
        repo_root,
        paths,
        config_path,
        storage_root,
        snapshot,
        cleanup_pending,
        pending_runs,
    ))
}
pub(super) fn root(
    config: Option<&GraphInstallConfig>,
    config_path: &Path,
    state_dir: &Path,
) -> PathBuf {
    config
        .and_then(|value| value.storage_root.as_deref())
        .map(|path| resolve_config_path(path, config_path))
        .unwrap_or_else(|| {
            RepositoryLayout::new(state_dir)
                .managed()
                .storage_root()
                .to_path_buf()
        })
}
fn build(
    repo_root: PathBuf,
    paths: RepoPaths,
    config_path: PathBuf,
    storage_root: PathBuf,
    active_read: Option<Arc<ManagedReadSnapshot>>,
    cleanup_pending: bool,
    pending_runs: usize,
) -> RepoRuntime {
    let (db_path, manifest_path) =
        locations(active_read.as_deref(), paths.db_path, paths.manifest_path);
    let active_generation = active_read.as_ref().map(|s| s.generation_id.clone());
    RepoRuntime {
        repo_root,
        state_dir: paths.state_dir,
        db_path,
        manifest_path,
        config_path: Some(config_path),
        storage_mode: StorageMode::ManagedV2,
        storage_root: Some(storage_root),
        active_generation,
        writable: true,
        cleanup_pending,
        pending_runs,
        active_read,
        direct_read: None,
    }
}
fn locations(
    active: Option<&ManagedReadSnapshot>,
    db: PathBuf,
    manifest: PathBuf,
) -> (PathBuf, PathBuf) {
    match active {
        Some(s) => (s.db_path.clone(), s.manifest_path.clone()),
        None => (db, manifest),
    }
}

fn status(storage_root: &Path) -> Result<(Option<Arc<ManagedReadSnapshot>>, bool, usize), String> {
    let store = GraphStorage::managed(storage_root.to_path_buf());
    let (pending, pending_runs) = recovery::status(&store)?;
    let snapshot = store
        .read_snapshot(crate::api::graph_read::session::coordinated())
        .map_err(|error| error.to_string())?
        .map(Arc::new);
    let cleanup_pending = pending
        || (snapshot.is_some()
            && managed_cleanup_controls_pending(&ManagedLayout::new(storage_root)));
    Ok((snapshot, cleanup_pending, pending_runs))
}

fn validate_storage(root: &Path) -> Result<(), String> {
    for path in root.ancestors() {
        match path.symlink_metadata() {
            Ok(m) if !m.is_dir() => {
                return Err(format!("unsafe storage directory {}", path.display()))
            }
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.to_string()),
            _ => (),
        }
    }
    Ok(())
}
