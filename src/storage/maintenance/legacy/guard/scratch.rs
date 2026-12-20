use crate::storage::{
    locks::{FixedControlError, FixedControlScratch},
    maintenance::collection::budget::CleanupMemory,
};
pub(in crate::storage::maintenance::legacy) fn reserve(
    memory: &CleanupMemory,
) -> Result<FixedControlScratch, FixedControlError> {
    FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(FixedControlError::Resource)?,
    )
}
