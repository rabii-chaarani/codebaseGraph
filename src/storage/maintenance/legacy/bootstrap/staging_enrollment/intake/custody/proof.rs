pub(super) mod entries;

use super::roots;
use crate::storage::locks::FixedLockedFile;
use crate::storage::maintenance::collection::budget::MemoryReservation;

use std::fs::File;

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
