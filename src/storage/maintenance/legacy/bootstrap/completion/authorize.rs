use super::super::{LegacySourceOwner, PreparedLegacyScope};
use crate::storage::{
    locks::{FixedControlError as Error, FixedControlProblem as Problem},
    maintenance::{
        collection::budget::CleanupMemory,
        legacy::guard::{invalid, LegacyPhase},
    },
};

pub(super) fn current(
    prepared: &mut PreparedLegacyScope,
    owner: &LegacySourceOwner,
    memory: &CleanupMemory,
) -> Result<(), Error> {
    if !prepared.binding.is_current()?
        || !owner.is_current(memory)?
        || owner.pending_publication
        || owner.record.phase != LegacyPhase::Retiring
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
