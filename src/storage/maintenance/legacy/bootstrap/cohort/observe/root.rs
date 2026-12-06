mod files;
mod installation;

use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::guard::Observation;
use std::fs::File;
use std::path::PathBuf;

pub(super) struct ObservedRoot {
    pub(super) path: PathBuf,
    pub(super) root: RootedDirectory,
    pub(super) gate: File,
    pub(super) state: File,
    pub(super) control: Observation,
}

pub(super) fn observe(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<Option<ObservedRoot>, FixedControlError> {
    let Some((path, root)) = installation::open(target, memory)? else {
        return Ok(None);
    };
    let Some((state, gate, control)) = files::observe(&root)? else {
        return Ok(None);
    };
    Ok(Some(ObservedRoot {
        path,
        root,
        gate,
        state,
        control,
    }))
}
