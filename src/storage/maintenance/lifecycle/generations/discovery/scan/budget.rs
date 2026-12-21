use crate::storage::maintenance::{
    collection::budget::{CleanupMemory, MemoryReservation, ResourceLimit},
    lifecycle::generation_gate::receipts::archive::observation_bytes,
};

use crate::storage::maintenance::lifecycle::generations::PATH_BYTES;

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, ResourceLimit> {
    memory.reserve(8 * PATH_BYTES + 65536 + observation_bytes(3))
}
