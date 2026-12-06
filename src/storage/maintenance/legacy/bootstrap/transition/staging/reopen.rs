use super::apply::advance;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyStagingScope,
};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
};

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
