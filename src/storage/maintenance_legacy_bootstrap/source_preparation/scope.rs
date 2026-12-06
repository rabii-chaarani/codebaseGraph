use super::prepare_legacy_scope_source;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::PreparedTargetBinding;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_legacy_bootstrap::{
    scope_layout::prepare::prepare, LegacyScope, PreparedLegacyScope, PreparedSourceObservation,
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
