use super::super::{LegacySourceOwner, PreparedLegacyScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
};

pub(super) fn current(
    prepared: &mut PreparedLegacyScope,
    owner: &LegacySourceOwner,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if !prepared.binding.is_current()?
        || !owner.is_current(memory)?
        || owner.pending_publication
        || owner.record.phase != LegacyPhase::Retiring
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
