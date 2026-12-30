use super::binding::WorkspaceOutputBinding;
use super::lease::WorkspaceOutputLease;
use crate::storage::locks::RootedDirectory;
use std::fs::File;

mod reopen;

/// A completed output that retains the writer lease through origin creation.
pub(crate) struct WorkspaceCompletedOutput {
    pub(super) file: File,
    pub(super) parent: RootedDirectory,
    pub(super) binding: WorkspaceOutputBinding,
    pub(super) len: u64,
    pub(super) digest: [u8; 32],
    pub(super) scope: WorkspaceOutputLease,
}

impl WorkspaceCompletedOutput {
    pub(crate) fn origin_binding(&self) -> WorkspaceOutputBinding {
        // The binding retains the file identity and operation nonce that
        // were checked when the output became complete.
        self.binding
    }

    pub(crate) fn len(&self) -> u64 {
        self.len
    }

    pub(crate) fn digest(&self) -> [u8; 32] {
        self.digest
    }
}

pub(in crate::storage::maintenance::lifecycle::controls) mod consumed;
