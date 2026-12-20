use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, ReservedBytes},
        lifecycle::controls::SELECTOR_BYTES,
    },
};

pub(super) fn reserve(memory: &CleanupMemory) -> Result<ReservedBytes, FixedControlError> {
    memory
        .reserve(8 * SELECTOR_BYTES)
        .map_err(FixedControlError::Resource)?
        .bytes(8 * SELECTOR_BYTES)
        .map_err(FixedControlError::Resource)
}
