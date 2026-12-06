use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyStagingScope;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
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
