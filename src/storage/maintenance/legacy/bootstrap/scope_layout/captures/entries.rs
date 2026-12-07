mod directories;
mod files;

use super::super::{charge::scratch, plan::Plan};
use super::Entry;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FixedControlError, FixedControlScratch};
use crate::storage::maintenance::collection::budget::CleanupMemory;

pub(super) fn read(
    target: &MaintenanceTarget,
    plan: &Plan,
    memory: &CleanupMemory,
) -> Result<([Entry; 10], FixedControlScratch), FixedControlError> {
    let mut scratch = scratch(memory)?;
    let [root, repository, artifact, member] =
        directories::entries(target, &plan.location, &mut scratch)?;
    let [database, manifest, writer, family, native, root_use] =
        files::entries(&plan.location, &plan.paths, &mut scratch)?;
    let entries = [
        root, repository, artifact, member, database, manifest, writer, family, native, root_use,
    ];
    Ok((entries, scratch))
}
