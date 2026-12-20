use super::super::super::{LegacySourceOwner, PreparedLegacyStagingScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::{
    collection::budget::{CleanupMemory, MemoryReservation, MutationGrant},
    legacy::guard::{invalid, LegacyPhase},
};

pub(super) fn current(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &LegacySourceOwner,
    memory: &CleanupMemory,
    grant: &mut MutationGrant,
) -> Result<MemoryReservation, FixedControlError> {
    let floor = super::super::reserve(grant, memory)?;
    if !owner.staging
        || owner.pending_publication
        || owner.record.phase == LegacyPhase::Active
        || !prepared.binding.is_current()?
        || !owner.is_current(memory)?
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(floor)
}
