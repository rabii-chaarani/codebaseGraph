use crate::storage::locks::FixedLockedFile;
use std::fs::File;
use {
    crate::storage::maintenance::legacy::bootstrap::staging_enrollment::intake::custody::roots::Roots,
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
};

pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) struct Enrolled {
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) owner:
        LegacySourceOwner,
    pub(super) _state: File,
    pub(super) gate: FixedLockedFile,
    pub(super) roots: Roots,
}
