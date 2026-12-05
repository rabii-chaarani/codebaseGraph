use crate::error::NativeError;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryReservation};
use crate::storage::maintenance_generation_gate::receipts::final_record::format::FINAL_BYTES;
use crate::storage::maintenance_generation_gate::receipts::origin::format::ORIGIN_BYTES;
use crate::storage::maintenance_generation_gate::receipts::origin::model::Origin;

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, NativeError> {
    memory
        .reserve(ORIGIN_BYTES * 3 + FINAL_BYTES * 3 + 8192 + std::mem::size_of::<Origin>() * 2)
        .map_err(|_| NativeError::InvalidInput("generation_memory_limit".into()))
}
