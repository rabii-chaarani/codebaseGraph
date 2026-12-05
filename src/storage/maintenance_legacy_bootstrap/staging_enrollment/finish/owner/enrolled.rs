use crate::storage::locks::FixedLockedFile;
use crate::storage::maintenance_legacy_bootstrap::{
    staging_enrollment::intake::custody::roots::Roots, LegacySourceOwner,
};
use std::fs::File;

pub(in crate::storage::maintenance_legacy_bootstrap::staging_enrollment) struct Enrolled {
    pub(in crate::storage::maintenance_legacy_bootstrap::staging_enrollment) owner:
        LegacySourceOwner,
    pub(super) _state: File,
    pub(super) gate: FixedLockedFile,
    pub(super) roots: Roots,
}
