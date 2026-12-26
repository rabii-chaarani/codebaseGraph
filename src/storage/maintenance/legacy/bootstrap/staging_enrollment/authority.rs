mod access;

use crate::storage::locks::{FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;

pub(crate) struct LegacyStagingEnrollmentAuthority<'a> {
    pub(in crate::storage::maintenance::legacy::bootstrap) root: &'a RootedDirectory,
    pub(in crate::storage::maintenance::legacy::bootstrap) staging: &'a RootedDirectory,
    pub(in crate::storage::maintenance::legacy::bootstrap) _gate: &'a FixedLockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap) version: LegacyClosedVersion,
}
