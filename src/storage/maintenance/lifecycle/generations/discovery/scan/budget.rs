use crate::storage::maintenance::lifecycle::generation_gate::receipts::archive::observation_bytes;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

#[cfg(windows)]
const PATH_BYTES: usize = 65536;
#[cfg(not(windows))]
const PATH_BYTES: usize = 4096;

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, ResourceLimit> {
    memory.reserve(8 * PATH_BYTES + 65536 + observation_bytes(3))
}
