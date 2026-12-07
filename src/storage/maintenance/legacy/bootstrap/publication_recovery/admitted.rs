use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::invalid;
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

pub(super) fn reserve(
    binding: &mut PreparedTargetBinding,
    memory: &CleanupMemory,
    grant: &mut MutationGrant,
) -> Result<MemoryReservation, FixedControlError> {
    if !binding.is_current()? {
        return Err(invalid(Problem::Changed));
    }
    let floor = memory.reserve(24576).map_err(FixedControlError::Resource)?;
    grant.take_entries(12)?;
    Ok(floor)
}
