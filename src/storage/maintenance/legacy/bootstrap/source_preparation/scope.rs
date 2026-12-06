use super::prepare_legacy_scope_source;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::legacy::bootstrap::scope_layout::prepare::prepare,
    crate::storage::maintenance::legacy::bootstrap::LegacyScope,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
    crate::storage::maintenance::legacy::bootstrap::PreparedSourceObservation,
};

pub(crate) fn prepare_legacy_scope(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    scope: LegacyScope<'_>,
    freeze_cache: bool,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedLegacyScope>, FixedControlError> {
    let mut prepared = prepare(target, binding, scope, freeze_cache, memory)?;
    prepare_legacy_scope_source(&mut prepared, target, memory)?;
    prepared.observation = PreparedSourceObservation::read(
        &prepared.location.root,
        &prepared.paths.controls,
        None,
        memory,
    )?;
    Ok(prepared)
}
