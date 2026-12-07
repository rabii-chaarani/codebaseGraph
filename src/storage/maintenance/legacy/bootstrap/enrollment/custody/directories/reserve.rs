use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner;
use std::path::Path;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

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
