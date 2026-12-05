use crate::storage::locks::{FixedLockedFile, RootedDirectory};
use std::fs::File;

pub(in crate::storage::maintenance_legacy_bootstrap::completion) struct Custody<'a> {
    pub(in crate::storage::maintenance_legacy_bootstrap::completion) parent: RootedDirectory,
    pub(in crate::storage::maintenance_legacy_bootstrap::completion) artifact_use:
        Option<FixedLockedFile>,
    pub(in crate::storage::maintenance_legacy_bootstrap::completion) _artifact:
        Option<RootedDirectory>,
    pub(in crate::storage::maintenance_legacy_bootstrap::completion) _state: File,
    pub(in crate::storage::maintenance_legacy_bootstrap::completion) _gate: FixedLockedFile,
    pub(in crate::storage::maintenance_legacy_bootstrap::completion) _writer: FixedLockedFile,
    pub(in crate::storage::maintenance_legacy_bootstrap::completion) root: RootedDirectory,
    pub(in crate::storage::maintenance_legacy_bootstrap::completion) member_name: &'a [u8],
}
