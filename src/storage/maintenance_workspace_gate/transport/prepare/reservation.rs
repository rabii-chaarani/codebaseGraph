use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, ReservedBytes};
use crate::storage::maintenance_controls::SELECTOR_BYTES;

pub(super) fn reserve(memory: &CleanupMemory) -> Result<ReservedBytes, FixedControlError> {
    memory
        .reserve(8 * SELECTOR_BYTES)
        .map_err(FixedControlError::Resource)?
        .bytes(8 * SELECTOR_BYTES)
        .map_err(FixedControlError::Resource)
}
