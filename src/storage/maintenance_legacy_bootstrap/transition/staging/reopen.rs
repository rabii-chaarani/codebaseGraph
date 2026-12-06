use super::apply::advance;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_legacy_bootstrap::{LegacySourceOwner, PreparedLegacyStagingScope};
use crate::storage::maintenance_legacy_guard::{invalid, LegacyPhase};

#[cfg(test)]
pub(crate) fn abort_legacy_staging_preparation(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &mut LegacySourceOwner,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if owner.record.phase != LegacyPhase::Preparing {
        return Err(invalid(Problem::InvalidRecord));
    }
    advance(prepared, owner, LegacyPhase::Active, grant, memory)
}

pub(crate) fn reopen_completed_legacy_staging(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &mut LegacySourceOwner,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if owner.record.phase != LegacyPhase::Removed {
        return Err(invalid(Problem::Changed));
    }
    advance(prepared, owner, LegacyPhase::Active, grant, memory)
}
