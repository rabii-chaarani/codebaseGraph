use super::*;
pub(super) fn worker_control_paths(
    options: &MaterializeOptions,
) -> Result<(PathBuf, PathBuf), String> {
    if let Some(storage_root) = options.storage_root.as_ref() {
        let layout = ManagedLayout::new(storage_root);
        return Ok((layout.worker_lock_path(), layout.worker_state_path()));
    }
    let db_path = options
        .db
        .as_ref()
        .ok_or_else(|| "materialization worker requires a database path".to_string())?;
    let manifest_path = options
        .manifest
        .as_ref()
        .ok_or_else(|| "materialization worker requires a manifest path".to_string())?;
    let layout = DirectLayout::new(db_path, manifest_path);
    Ok((layout.worker_lock_path(), layout.worker_state_path()))
}

pub(super) fn worker_state_path(options: &MaterializeOptions) -> Result<PathBuf, String> {
    worker_control_paths(options).map(|(_, state)| state)
}

pub(super) fn initialize_fresh_worker_domain(options: &MaterializeOptions) -> Result<(), String> {
    let Some(storage) = options.storage_root.as_ref() else {
        if let (Some(database), Some(manifest)) = (&options.db, &options.manifest) {
            crate::storage::maintenance::lifecycle::ownership::initialize_fresh_direct_domain(
                &DirectLayout::new(database, manifest),
            )
            .map_err(|error| error.to_string())?;
        }
        return Ok(());
    };
    crate::storage::maintenance::lifecycle::ownership::initialize_fresh_managed_domain(
        &ManagedLayout::new(storage),
    )
    .map_err(|error| error.to_string())?;
    Ok(())
}
