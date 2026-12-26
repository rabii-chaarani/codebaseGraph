use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::budget::{
    CleanupMemory, MemoryReservation, ResourceLimit,
};

/// Charge temporary path construction for the whole observation. The walker
/// separately reserves fixed tables and the physical visitor's scratch space.
pub(super) fn reserve(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, ResourceLimit> {
    let size = crate::storage::inventory::data_path_bytes(target)
        .and_then(|n| n.checked_mul(16))
        .and_then(|n| n.checked_add(65536))
        .ok_or(ResourceLimit::ArithmeticOverflow)?;

    memory.reserve(size)
}
