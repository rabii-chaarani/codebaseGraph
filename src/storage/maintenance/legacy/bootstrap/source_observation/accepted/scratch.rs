use crate::storage::locks::{FixedControlError, FixedControlScratch};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

#[inline(never)]
pub(in crate::storage::maintenance::legacy::bootstrap) fn boxed(
    memory: &CleanupMemory,
) -> Result<MemoryBox<FixedControlScratch>, FixedControlError> {
    let reservation = memory
        .reserve(FixedControlScratch::required_bytes())
        .map_err(FixedControlError::Resource)?;
    let scratch = FixedControlScratch::new(reservation)?;
    MemoryBox::new(scratch, memory).map_err(FixedControlError::Resource)
}
