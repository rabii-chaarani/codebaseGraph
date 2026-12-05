use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryReservation};
use crate::storage::maintenance_legacy_bootstrap::LegacySourceOwner;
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
