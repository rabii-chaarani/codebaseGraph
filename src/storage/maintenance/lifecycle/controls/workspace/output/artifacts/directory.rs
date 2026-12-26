use super::super::binding::WorkspaceOutputBinding;
use super::super::lease::WorkspaceOutputLease;
use crate::storage::locks::RootedDirectory;

mod create;
mod lifecycle;
mod receipt;

/// Proof of an actual directory creation. Keep the writer guards and both
/// namespace handles through the optional origin receipt write.
pub(crate) struct WorkspaceCreatedDirectory {
    directory: RootedDirectory,
    parent: RootedDirectory,
    binding: WorkspaceOutputBinding,
    scope: WorkspaceOutputLease,
}
