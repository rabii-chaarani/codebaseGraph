use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FixedControlError, FixedControlScratch};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

use super::super::PreparedLegacyScope;

pub(super) fn reserve(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, FixedControlError> {
    let overflow = || FixedControlError::Resource(ResourceLimit::ArithmeticOverflow);
    let mut charge = std::mem::size_of::<PreparedLegacyScope>() + 65536;
    for path in [&target.repository_root, &target.state_root] {
        let len = path.as_os_str().as_encoded_bytes().len();
        let bytes = len.checked_mul(32).ok_or_else(overflow)?;
        charge = charge.checked_add(bytes).ok_or_else(overflow)?;
    }
    memory.reserve(charge).map_err(FixedControlError::Resource)
}

pub(super) fn scratch(memory: &CleanupMemory) -> Result<FixedControlScratch, FixedControlError> {
    FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(FixedControlError::Resource)?,
    )
}
