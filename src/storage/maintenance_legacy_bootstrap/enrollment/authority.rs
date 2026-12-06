mod coverage;
mod directories;
mod identities;

use crate::storage::locks::{FixedLockedFile, RootedDirectory};
use crate::storage::maintenance_legacy_guard::LegacyScopeKind;
use crate::storage::maintenance_scheduler::LegacyQuiescenceConfirmation;

/// Borrows the live exclusive guards used for ordinary legacy enrollment.
pub(crate) struct LegacyEnrollmentAuthority<'a> {
    pub(in crate::storage::maintenance_legacy_bootstrap) kind: LegacyScopeKind,
    pub(in crate::storage::maintenance_legacy_bootstrap) directory: &'a RootedDirectory,
    pub(in crate::storage::maintenance_legacy_bootstrap) artifact: &'a RootedDirectory,
    pub(in crate::storage::maintenance_legacy_bootstrap) member: &'a RootedDirectory,
    pub(in crate::storage::maintenance_legacy_bootstrap) writer: &'a FixedLockedFile,
    pub(in crate::storage::maintenance_legacy_bootstrap) root_use: &'a FixedLockedFile,
    pub(in crate::storage::maintenance_legacy_bootstrap) _family: &'a FixedLockedFile,
    pub(in crate::storage::maintenance_legacy_bootstrap) _native: &'a FixedLockedFile,
    pub(in crate::storage::maintenance_legacy_bootstrap) _gate: &'a FixedLockedFile,
    pub(in crate::storage::maintenance_legacy_bootstrap) _confirmation:
        Option<&'a LegacyQuiescenceConfirmation<'a>>,
    pub(in crate::storage::maintenance_legacy_bootstrap) incarnation: [u8; 32],
}
