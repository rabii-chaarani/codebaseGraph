use crate::storage::{
    inventory::MaintenanceTarget,
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryReservation, ResourceLimit},
        legacy::bootstrap::PreparedLegacyStagingScope,
    },
};

pub(super) fn reserve(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, FixedControlError> {
    let path_bytes = target.state_root.as_os_str().as_encoded_bytes().len();
    let charge = std::mem::size_of::<PreparedLegacyStagingScope>()
        .checked_add(32768)
        .and_then(|base| base.checked_add(path_bytes.checked_mul(8)?))
        .ok_or(FixedControlError::Resource(
            ResourceLimit::ArithmeticOverflow,
        ))?;
    memory.reserve(charge).map_err(FixedControlError::Resource)
}
