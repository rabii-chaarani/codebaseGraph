mod coverage;
mod directories;
mod identities;

use crate::storage::locks::{FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use crate::storage::maintenance::legacy::guard::LegacyScopeKind;

/// Borrows the live exclusive guards used for ordinary legacy enrollment.
pub(crate) struct LegacyEnrollmentAuthority<'a> {
    pub(in crate::storage::maintenance::legacy::bootstrap) kind: LegacyScopeKind,
    pub(in crate::storage::maintenance::legacy::bootstrap) directory: &'a RootedDirectory,
    pub(in crate::storage::maintenance::legacy::bootstrap) artifact: &'a RootedDirectory,
    pub(in crate::storage::maintenance::legacy::bootstrap) member: &'a RootedDirectory,
    pub(in crate::storage::maintenance::legacy::bootstrap) writer: &'a FixedLockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap) root_use: &'a FixedLockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap) _family: &'a FixedLockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap) _native: &'a FixedLockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap) _gate: &'a FixedLockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap) _confirmation:
        Option<&'a LegacyQuiescenceConfirmation<'a>>,
    pub(in crate::storage::maintenance::legacy::bootstrap) incarnation: [u8; 32],
}
