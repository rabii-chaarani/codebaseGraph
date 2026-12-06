use super::apply::advance;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_legacy_association::LegacyAssociation;
use crate::storage::maintenance_legacy_bootstrap::{LegacySourceOwner, PreparedLegacyScope};
use crate::storage::maintenance_legacy_guard::{invalid, LegacyPhase};

/// Matching producer facts may advance a genuinely closed source into effects.
/// Actual destination admission/reference exclusion remains with the consumer.
pub(crate) fn begin_legacy_retirement(
    prepared: &mut PreparedLegacyScope,
    owner: &mut LegacySourceOwner,
    association: &LegacyAssociation,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if owner.is_administrative()
        || owner.record.phase != LegacyPhase::Preparing
        || owner.record.database != Some(association.database_stamp())
        || owner.record.manifest != Some(association.manifest_stamp())
        || owner.record.cache != association.artifact_root_identity()
    {
        return Err(invalid(Problem::Changed));
    }
    advance(prepared, owner, LegacyPhase::Retiring, grant, memory)
}
