use super::super::super::{LegacySourceOwner, PreparedLegacyScope};
use crate::storage::{
    locks::{FixedControlError, FixedControlProblem as Problem},
    maintenance::{
        collection::budget::{CleanupMemory, MemoryReservation, MutationGrant},
        legacy::guard::{invalid, LegacyPhase, LegacyScopeKind},
    },
};

pub(super) fn current(
    prepared: &mut PreparedLegacyScope,
    owner: &LegacySourceOwner,
    memory: &CleanupMemory,
    grant: &mut MutationGrant,
) -> Result<MemoryReservation, FixedControlError> {
    let floor = super::super::reserve(grant, memory)?;
    if prepared.location.kind == LegacyScopeKind::ManagedAdministration
        || !prepared.binding.is_current()?
        || !owner.is_current(memory)?
        || owner.binding.root != prepared.captured.entries[0].stamp.unwrap().identity()
        || owner.pending_publication
        || owner.record.phase == LegacyPhase::Active
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(floor)
}
