pub(super) mod entries;

use super::roots;
use crate::storage::locks::{FixedControlError, FixedLockedFile};
use crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner;
use std::fs::File;
use std::path::Path;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) struct Custody {
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) state: File,
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) owner:
        FixedLockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) gate:
        FixedLockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) roots: roots::Roots,
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) created: bool,
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) floor:
        MemoryReservation,
}

pub(super) fn reserve(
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
