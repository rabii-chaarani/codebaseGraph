use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

pub(super) fn reserve(memory: &CleanupMemory) -> Result<ReservedBytes, FixedControlError> {
    memory
        .reserve(8 * SELECTOR_BYTES)
        .map_err(FixedControlError::Resource)?
        .bytes(8 * SELECTOR_BYTES)
        .map_err(FixedControlError::Resource)
}
