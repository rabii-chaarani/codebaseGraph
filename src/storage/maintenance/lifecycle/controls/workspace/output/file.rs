use super::binding::WorkspaceOutputBinding;
use super::lease::WorkspaceOutputLease;
use crate::storage::locks::RootedDirectory;
use sha2::Sha256;
use std::fs::File;

mod create;
pub(super) mod finish;
mod receipt;
mod write;

/// A newly created output tied to its writer lease and accepted byte stream.
pub(crate) struct WorkspaceOutputFile {
    file: File,
    parent: RootedDirectory,
    binding: WorkspaceOutputBinding,
    accepted: Option<u64>,
    hash: Sha256,
    scope: WorkspaceOutputLease,
}
