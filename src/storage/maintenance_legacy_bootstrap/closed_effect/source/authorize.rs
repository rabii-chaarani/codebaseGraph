use super::super::super::{LegacySourceOwner, PreparedLegacyScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_guard::{invalid, LegacyPhase, LegacyScopeKind};

pub(super) fn current(
    prepared: &mut PreparedLegacyScope,
    owner: &LegacySourceOwner,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if prepared.location.kind == LegacyScopeKind::ManagedAdministration
        || !prepared.binding.is_current()?
        || !owner.is_current(memory)?
        || owner.binding.root != prepared.captured.entries[0].stamp.unwrap().identity()
        || owner.pending_publication
        || owner.record.phase == LegacyPhase::Active
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
