use crate::storage::{
    locks::FixedControlError,
    maintenance::collection::budget::{CleanupMemory, ReservedBytes},
};

pub(super) fn reserve(
    memory: &CleanupMemory,
    len: usize,
    metadata_bytes: usize,
) -> Result<ReservedBytes, FixedControlError> {
    memory
        .reserve(len + metadata_bytes)
        .map_err(FixedControlError::Resource)?
        .bytes(len)
        .map_err(FixedControlError::Resource)
}
