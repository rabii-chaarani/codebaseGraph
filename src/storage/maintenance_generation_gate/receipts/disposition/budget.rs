use crate::error::NativeError;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryReservation};
use crate::storage::maintenance_generation_gate::receipts::archive::observation_bytes;

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, NativeError> {
    memory
        .reserve(8192 + observation_bytes(2))
        .map_err(|_| NativeError::InvalidInput("generation_memory_limit".into()))
}
