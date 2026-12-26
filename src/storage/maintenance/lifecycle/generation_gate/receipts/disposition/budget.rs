use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::archive::observation_bytes;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, NativeError> {
    memory
        .reserve(8192 + observation_bytes(2))
        .map_err(|_| NativeError::InvalidInput("generation_memory_limit".into()))
}
