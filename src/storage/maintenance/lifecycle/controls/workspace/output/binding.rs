use crate::storage::locks::FileIdentity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WorkspaceOutputBinding {
    pub(crate) scope: super::scope::WorkspaceOriginScope,
    pub(crate) parent: FileIdentity,
    pub(crate) output: FileIdentity,
    pub(crate) operation: [u8; 32],
    pub(crate) name: [u8; 255],
    pub(crate) name_len: u8,
}
