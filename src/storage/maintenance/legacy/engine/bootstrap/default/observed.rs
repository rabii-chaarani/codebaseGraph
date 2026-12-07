use crate::storage::maintenance::legacy::engine::{
    source, CleanupMemory, FixedControlError, LegacyPreparationState, LegacyScope,
    MaintenanceTarget, MemoryBox, PreparedLegacyScope, PreparedTargetBinding,
};

use super::paths;

pub(super) fn prepare(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    state: &LegacyPreparationState,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<PreparedLegacyScope>>, FixedControlError> {
    let Some((pair, artifact)) = paths::locate(target) else {
        return Ok(None);
    };
    let mut scope = source::prepare_legacy_scope(
        target,
        binding,
        LegacyScope::DefaultDirect {
            pair: &pair,
            artifact_root: &artifact,
        },
        true,
        memory,
    )?;
    scope.prepare_enrollment_metadata(state.request_metadata, memory)?;
    scope.has_accepted_job(memory)?;
    Ok(Some(scope))
}
