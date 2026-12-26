use super::{CleanupMemory, FixedControlError, Path, ReferenceDomain};
use crate::storage::locks::FixedControlScratch;
use {
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

pub(super) fn reserve(
    root: &Path,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, FixedControlError> {
    let bytes = root
        .as_os_str()
        .as_encoded_bytes()
        .len()
        .checked_add(domain.artifact_root().as_os_str().as_encoded_bytes().len())
        .and_then(|n| n.checked_add(1024))
        .and_then(|n| n.checked_mul(40))
        .and_then(|n| n.checked_add(32768))
        .ok_or(FixedControlError::Resource(
            ResourceLimit::ArithmeticOverflow,
        ))?;
    memory.reserve(bytes).map_err(FixedControlError::Resource)
}

pub(super) fn scratch(memory: &CleanupMemory) -> Result<FixedControlScratch, FixedControlError> {
    let reservation = memory
        .reserve(FixedControlScratch::required_bytes())
        .map_err(FixedControlError::Resource)?;
    FixedControlScratch::new(reservation)
}
