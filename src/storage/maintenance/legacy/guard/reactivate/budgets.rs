use super::SourceAddress;
use {crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlScratch};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

pub(super) fn memory() -> Result<CleanupMemory, FixedControlError> {
    CleanupMemory::new(1024 * 1024).map_err(FixedControlError::Resource)
}

pub(super) fn charge_paths(
    memory: &CleanupMemory,
    address: &SourceAddress<'_>,
) -> Result<MemoryReservation, FixedControlError> {
    let path_charge = address
        .database
        .as_os_str()
        .as_encoded_bytes()
        .len()
        .checked_add(address.manifest.as_os_str().as_encoded_bytes().len())
        .and_then(|size| size.checked_mul(16))
        .and_then(|size| size.checked_add(32768))
        .ok_or(FixedControlError::Resource(
            ResourceLimit::ArithmeticOverflow,
        ))?;
    memory
        .reserve(path_charge)
        .map_err(FixedControlError::Resource)
}

pub(super) fn scratch(memory: &CleanupMemory) -> Result<FixedControlScratch, FixedControlError> {
    FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(FixedControlError::Resource)?,
    )
}
