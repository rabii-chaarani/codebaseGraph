use super::apply::advance;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_legacy_bootstrap::{LegacySourceOwner, PreparedLegacyStagingScope};
use crate::storage::maintenance_legacy_guard::{invalid, LegacyPhase};
use crate::storage::maintenance_legacy_staging::StagingAssociation;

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
