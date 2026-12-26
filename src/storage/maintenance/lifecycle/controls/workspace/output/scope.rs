use crate::storage::locks::FileIdentity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WorkspaceOriginScope {
    pub(crate) root: FileIdentity,
    pub(crate) coordination: FileIdentity,
    pub(crate) registration: FileIdentity,
    pub(crate) publication_binding: FileIdentity,
    pub(crate) incarnation: [u8; 32],
    pub(crate) registry: FileIdentity,
}
