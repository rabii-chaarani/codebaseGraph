use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryReservation};
use crate::storage::{locks::FixedControlError, maintenance::legacy::bootstrap::LegacySourceOwner};
use std::path::Path;

pub(super) fn owner(
    root: &Path,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, FixedControlError> {
    memory
        .reserve(
            std::mem::size_of::<LegacySourceOwner>()
                + 24576
                + root.as_os_str().as_encoded_bytes().len() * 4,
        )
        .map_err(FixedControlError::Resource)
}
