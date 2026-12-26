use crate::storage::maintenance::legacy::engine::{
    invalid, locks, CleanupMemory, FixedControlError, MaintenanceTarget, PathBuf, RootedDirectory,
};

use crate::storage::layout::managed::paths::generation_root;
use crate::storage::maintenance::inspection::projection::project_binding;

mod pointer;

#[inline(never)]
pub(in crate::storage::maintenance::legacy::engine) fn active_generation(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<Option<(PathBuf, PathBuf)>, FixedControlError> {
    let _floor = memory.reserve(32768).map_err(FixedControlError::Resource)?;
    let configured = project_binding(target, memory).map_err(|_| invalid())?;
    if configured.direct.is_some() {
        return Ok(None);
    }
    let storage = configured.storage;
    let root = RootedDirectory::open_readonly_root(
        &storage,
        locks::path_identity(&storage).map_err(|_| invalid())?,
    )?;
    let Some(id) = pointer::read(&root)? else {
        return Ok(None);
    };
    let generation = generation_root(&storage, &id).map_err(|_| invalid())?;
    Ok(Some((storage, generation)))
}
