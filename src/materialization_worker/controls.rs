use super::*;
pub(super) fn worker_control_paths(
    options: &MaterializeOptions,
) -> Result<(PathBuf, PathBuf), String> {
    if let Some(storage_root) = options.storage_root.as_ref() {
        let layout = ManagedLayout::new(storage_root);
        return Ok((layout.worker_lock_path(), layout.worker_state_path()));
    }
    let layout = super::paths::direct_layout(options)?;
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
