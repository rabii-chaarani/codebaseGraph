mod budget;
mod pins;

use super::PinnedDirectories;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::invalid;
use std::path::Path;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

pub(in crate::storage::maintenance::legacy::bootstrap::staging_scope) fn prepare<'a>(
    target: &'a MaintenanceTarget,
    staging_root: &'a Path,
    memory: &CleanupMemory,
) -> Result<(PinnedDirectories<'a>, MemoryReservation), FixedControlError> {
    let floor = budget::reserve(target, memory)?;
    if target.state_root != target.repository_root.join(".codebaseGraph")
        || staging_root != target.state_root.join("native-staging")
    {
        return Err(invalid(Problem::InvalidRecord));
    }
    Ok((pins::open(target, staging_root, memory)?, floor))
}
