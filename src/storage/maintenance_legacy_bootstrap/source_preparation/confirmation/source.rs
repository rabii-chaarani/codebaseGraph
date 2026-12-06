use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::{
    capture_legacy_confirmation_source, LegacyConfirmationSource,
};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_bootstrap::{
    source_observation::accepted_source_observation, PreparedLegacyScope,
};
use crate::storage::maintenance_legacy_guard::{
    LegacyPhase, LegacyScopeKind, SourceCreationCapsule,
};

pub(in crate::storage::maintenance_legacy_bootstrap::source_preparation) fn source(
    prepared: &PreparedLegacyScope,
    target: &MaintenanceTarget,
    pending: Option<&SourceCreationCapsule>,
    memory: &CleanupMemory,
) -> Result<Option<LegacyConfirmationSource>, FixedControlError> {
    if prepared.location.kind != LegacyScopeKind::DefaultDirect {
        return Ok(None);
    }
    if let Some(capsule) = pending {
        return Ok(capsule.permission.root_default_source);
    }
    let accepted =
        accepted_source_observation(&prepared.location.root, &prepared.paths.controls, memory)?;
    if let Some(accepted) =
        accepted.filter(|entry| entry.1.phase != LegacyPhase::Active || entry.1.operator_pending)
    {
        return Ok(accepted.1.root_default_source);
    }
    capture_legacy_confirmation_source(target, memory).map(Some)
}
