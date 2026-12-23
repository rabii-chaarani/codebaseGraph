//! Live producer scratch only. Receipts remain for terminal collection.
use super::super::creation;
use super::{RootedDirectory, WorkspaceCompletedOutput, WorkspaceOutputBinding};
use crate::error::NativeError;
use crate::storage::run_workspace::ParentRunScope;
mod admission;
mod release;
mod verify;

/// Facts captured while the exclusive output and its completion receipt
/// are both live. A COPY statement or a path alone cannot produce them.
#[derive(Clone, Debug)]
pub(crate) struct JsonInput {
    binding: WorkspaceOutputBinding,
    len: u64,
    digest: [u8; 32],
}

/// Hold one root and its publication lease across all sequential COPYs.
/// Each leaf is reopened and verified only after the child has exited.
pub(crate) struct StagingParent {
    run: ParentRunScope,
    staging: RootedDirectory,
}

mod capture;
