use super::apply::advance;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::staging::StagingAssociation;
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

pub(crate) fn begin_legacy_staging_retirement(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &mut LegacySourceOwner,
    facts: &StagingAssociation,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if owner.record.phase != LegacyPhase::Preparing
        || facts.root_identity() != owner.record.member
        || facts.repository_identity() != owner.binding.repository
        || facts.source_context() != owner.closed_version().context_digest()
    {
        return Err(invalid(Problem::Changed));
    }
    advance(prepared, owner, LegacyPhase::Retiring, grant, memory)
}
