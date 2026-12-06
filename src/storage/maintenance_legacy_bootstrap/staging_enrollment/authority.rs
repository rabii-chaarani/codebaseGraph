mod access;

use crate::storage::locks::{FixedLockedFile, RootedDirectory};
use crate::storage::maintenance_legacy_bootstrap::LegacyClosedVersion;

pub(crate) struct LegacyStagingEnrollmentAuthority<'a> {
    pub(in crate::storage::maintenance_legacy_bootstrap) root: &'a RootedDirectory,
    pub(in crate::storage::maintenance_legacy_bootstrap) staging: &'a RootedDirectory,
    pub(in crate::storage::maintenance_legacy_bootstrap) _gate: &'a FixedLockedFile,
    pub(in crate::storage::maintenance_legacy_bootstrap) version: LegacyClosedVersion,
}
