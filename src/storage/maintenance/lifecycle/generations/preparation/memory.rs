use super::failure::PreparationError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};
use {
    crate::storage::maintenance::lifecycle::generations::inventory::GenerationInventory,
    crate::storage::maintenance::lifecycle::generations::leaf::PreparedGeneration,
};

#[cfg(windows)]
const PATH_BYTES: usize = 65536;
#[cfg(not(windows))]
const PATH_BYTES: usize = 4096;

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
