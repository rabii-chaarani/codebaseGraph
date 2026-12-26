use super::PreparedTerminalWorkspace;
use crate::storage::locks::FileIdentity;
use sha2::{Digest, Sha256};

#[derive(Clone, Copy)]
pub(crate) struct WorkspaceMetadataProof {
    pub(crate) identity: FileIdentity,
    pub(crate) operation: [u8; 32],
    pub(crate) receipt: Option<FileIdentity>,
}

impl PreparedTerminalWorkspace {
    pub(crate) fn metadata_proofs(&self) -> [Option<WorkspaceMetadataProof>; 3] {
        self.frame.control.metadata_creators.map(|creator| {
            creator.map(|creator| WorkspaceMetadataProof {
                identity: creator.identity,
                operation: creator.operation,
                receipt: creator.receipt,
            })
        })
    }

    pub(crate) fn scope_digest(&self) -> [u8; 32] {
        Sha256::digest(self.frame.scope.encode()).into()
    }
}
