use crate::storage::maintenance::legacy::engine::{
    source, CleanupMemory, FixedControlError, LegacyPreparationState, LegacyScope,
    MaintenanceTarget, MemoryBox, PreparedLegacyScope, PreparedTargetBinding,
};

use std::path::Path;

pub(super) fn prepare(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    state: &mut LegacyPreparationState,
    (storage, generation): (&Path, &Path),
    memory: &CleanupMemory,
) -> Result<Option<(MemoryBox<PreparedLegacyScope>, bool)>, FixedControlError> {
    let mut scope = source::prepare_legacy_scope(
        target,
        binding,
        LegacyScope::ManagedAdministration {
            storage_root: storage,
            generation_root: generation,
        },
        false,
        memory,
    )?;
    scope.prepare_enrollment_metadata(state.request_metadata, memory)?;
    let accepted = scope.has_accepted_job(memory)?;
    if accepted {
        state.operator_required = false;
    }
    if !state.interest && !accepted {
        return Ok(None);
    }
    Ok(Some((scope, accepted)))
}
