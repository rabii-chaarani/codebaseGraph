use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};

pub(super) fn boxed<T>(
    value: T,
    memory: &CleanupMemory,
) -> Result<MemoryBox<T>, FixedControlError> {
    MemoryBox::new(value, memory).map_err(FixedControlError::Resource)
}
