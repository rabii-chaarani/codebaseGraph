mod assemble;
mod controls;
mod location;

use super::PreparedLegacyStagingScope;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use std::path::Path;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

/// Prepares the independent native staging scope in charged storage.
#[inline(never)]
pub(crate) fn prepare_legacy_staging_scope_boxed(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    staging_root: &Path,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedLegacyStagingScope>, FixedControlError> {
    let (directories, floor) = location::prepare(target, staging_root, memory)?;
    let controls = controls::prepare(target, memory)?;
    assemble::boxed(binding, directories, controls, floor, memory)
}
