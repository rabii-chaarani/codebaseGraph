use super::names::ControlName;
use super::FreshLifecycleFile;
use crate::storage::locks::FileIdentity;
use sha2::Sha256;
use std::cell::Cell;
use {
    crate::storage::maintenance::lifecycle::controls::WorkspaceOutputBinding,
    crate::storage::maintenance::lifecycle::controls::WorkspaceOutputLease,
};

mod fact;
mod receipt;

pub(crate) use fact::WorkspaceControlPublication;

/// Live metadata creator bound to its temporary name and intended destination
/// before writes begin. The optional receipt borrows the same writer scope.
pub(crate) struct WorkspaceCreatedControl {
    pub(super) fresh: FreshLifecycleFile,
    pub(super) intended: ControlName,
    pub(super) binding: WorkspaceOutputBinding,
    pub(super) accepted: Option<u64>,
    pub(super) hash: Sha256,
    pub(super) receipt: Cell<Option<FileIdentity>>,
    pub(super) scope: WorkspaceOutputLease,
}
