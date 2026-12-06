use crate::storage::inventory::MaintenanceTarget;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

/// Charge temporary path construction for the whole observation. The walker
/// separately reserves fixed tables and the physical visitor's scratch space.
pub(super) fn reserve(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, ResourceLimit> {
    let size = [&target.repository_root, &target.state_root]
        .iter()
        .map(|p| p.as_os_str().len())
        .sum::<usize>()
        .checked_add(
            target
                .storage_root
                .as_ref()
                .map_or(0, |p| p.as_os_str().len()),
        )
        .and_then(|n| {
            n.checked_add(target.direct_pair.as_ref().map_or(0, |p| {
                p.database.as_os_str().len() + p.manifest.as_os_str().len()
            }))
        })
        .and_then(|n| n.checked_mul(16))
        .and_then(|n| n.checked_add(65536))
        .ok_or(ResourceLimit::ArithmeticOverflow)?;

    memory.reserve(size)
}
