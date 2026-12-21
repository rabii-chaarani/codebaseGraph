use super::failure::PreparationError;
use crate::storage::maintenance::{
    collection::budget::{CleanupMemory, MemoryReservation},
    lifecycle::generations::{inventory::GenerationInventory, leaf::PreparedGeneration},
};

use crate::storage::maintenance::lifecycle::generations::PATH_BYTES;

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, PreparationError> {
    memory
        .reserve(
            std::mem::size_of::<PreparedGeneration>()
                + std::mem::size_of::<GenerationInventory>() * 4
                + 8 * PATH_BYTES
                + 24576,
        )
        .map_err(|_| PreparationError::Resource)
}
