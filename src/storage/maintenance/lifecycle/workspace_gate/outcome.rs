use crate::storage::locks::FileIdentity;

mod access;
pub(super) mod publisher;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorkspaceRemovalProgress {
    Pending,
    Complete,
}
/// This variant is constructed ONLY after this invocation's actual empty rmdir.
pub(crate) struct RemovedWorkspace {
    pub(super) root: FileIdentity,
    pub(super) nonce: [u8; 32],
    pub(super) source: u64,
}
/// Recovery fact is deliberately distinct: durable exact Removing intent plus
/// the same parent namespace and an absent exact name, under actual gate Excl.
pub(crate) struct RecoveredMissingWorkspace {
    pub(super) root: FileIdentity,
    pub(super) nonce: [u8; 32],
    pub(super) source: u64,
}
pub(crate) enum WorkspaceRootOutcome<'a> {
    Removed(&'a RemovedWorkspace),
    RecoveredMissing(&'a RecoveredMissingWorkspace),
}
