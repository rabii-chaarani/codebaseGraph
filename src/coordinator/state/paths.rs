use crate::api::context::resolve_runtime;
use crate::api::RepoSelector;
use crate::storage::layout::{direct::DirectLayout, managed::ManagedLayout};
use std::path::PathBuf;
#[derive(Clone, Debug)]
pub(in crate::coordinator) struct CoordinatorControlPaths {
    pub(in crate::coordinator) lock: PathBuf,
    pub(in crate::coordinator) state: PathBuf,
    pub(in crate::coordinator) managed_initialization: Option<ManagedLayout>,
    pub(in crate::coordinator) direct_initialization: Option<DirectLayout>,
}

pub(in crate::coordinator) fn coordinator_control_paths(
    selector: &RepoSelector,
) -> Result<CoordinatorControlPaths, String> {
    let runtime = resolve_runtime(selector)?;
    if let Some(storage_root) = runtime.storage_root.as_ref() {
        let layout = ManagedLayout::new(storage_root);
        return Ok(CoordinatorControlPaths {
            lock: layout.coordinator_lock_path(),
            state: layout.coordinator_state_path(),
            managed_initialization: Some(layout),
            direct_initialization: None,
        });
    }
    let layout = DirectLayout::new(&runtime.db_path, &runtime.manifest_path);
    Ok(CoordinatorControlPaths {
        lock: layout.coordinator_lock_path(),
        state: layout.coordinator_state_path(),
        managed_initialization: None,
        direct_initialization: Some(layout),
    })
}
