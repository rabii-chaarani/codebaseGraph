use crate::storage::locks::FileIdentity;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(in super::super) struct WorkspaceDirectoryIncarnation {
    pub(in super::super) identity: FileIdentity,
    pub(in super::super) nonce: [u8; 32],
}
