use crate::storage::locks::FileIdentity;

use super::WorkspaceRootOutcome;

impl WorkspaceRootOutcome<'_> {
    pub(crate) fn root_identity(&self) -> FileIdentity {
        match self {
            Self::Removed(x) => x.root,
            Self::RecoveredMissing(x) => x.root,
        }
    }
    pub(crate) fn incarnation(&self) -> [u8; 32] {
        match self {
            Self::Removed(x) => x.nonce,
            Self::RecoveredMissing(x) => x.nonce,
        }
    }
    pub(crate) fn source_epoch(&self) -> u64 {
        match self {
            Self::Removed(x) => x.source,
            Self::RecoveredMissing(x) => x.source,
        }
    }
}
