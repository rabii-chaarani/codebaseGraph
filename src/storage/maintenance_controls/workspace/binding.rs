use crate::storage::locks::FileIdentity;

mod decode;
mod encode;
mod links;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(in super::super) struct WorkspaceDirectoryIncarnation {
    pub(in super::super) identity: FileIdentity,
    pub(in super::super) nonce: [u8; 32],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(in super::super) struct WorkspaceBinding {
    pub(in super::super) root: FileIdentity,
    pub(in super::super) owner: FileIdentity,
    pub(in super::super) registry: FileIdentity,
    pub(in super::super) parent_root: FileIdentity,
    pub(in super::super) parent_coordination: FileIdentity,
    pub(in super::super) parent_cohort: FileIdentity,
    pub(in super::super) publication_binding: FileIdentity,
    pub(in super::super) nonce: [u8; 32],
    pub(in super::super) parent_nonce: [u8; 32],
    pub(in super::super) kind: u8,
    pub(in super::super) writers: FileIdentity,
    pub(in super::super) origins: FileIdentity,
    pub(in super::super) parent_record: Option<FileIdentity>,
    pub(in super::super) startup_gate: FileIdentity,
    pub(in super::super) created_directories: Option<[WorkspaceDirectoryIncarnation; 2]>,
    pub(in super::super) origins_nonce: [u8; 32],
}
