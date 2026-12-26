pub(super) mod confirmation;
mod coordination;
mod enrollment;
mod pending;
pub(super) mod scope;

use super::PreparedLegacyScope;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;

#[inline(never)]
pub(in crate::storage::maintenance::legacy::bootstrap) fn prepare_legacy_scope_source(
    prepared: &mut PreparedLegacyScope,
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let capsule = pending::boxed(prepared, memory)?;
    prepared.confirmation_source =
        confirmation::source(prepared, target, capsule.as_deref(), memory)?;
    if let Some(capsule) = capsule.as_ref() {
        prepared.captured.job = capsule.permission.job;
    }
    coordination::refresh(prepared, memory)
}
