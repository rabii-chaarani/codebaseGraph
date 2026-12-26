use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{
    path_identity, FixedControlError, FixedControlProblem as Problem, RootedDirectory,
};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::cohort_scope::configured;
use crate::storage::maintenance::legacy::guard::invalid;
use std::path::PathBuf;

pub(super) fn open(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<Option<(PathBuf, RootedDirectory)>, FixedControlError> {
    let config = configured::read(target, memory)?;
    if config.direct.is_some() {
        return Ok(None);
    }
    let path = config.storage;
    let identity = path_identity(&path).map_err(|_| invalid(Problem::Changed))?;
    let root = RootedDirectory::open_readonly_root(&path, identity)?;
    Ok(Some((path, root)))
}
