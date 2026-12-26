use crate::storage::locks::FileIdentity;

mod decode;
mod encode;

const BINDING_MAGIC: &[u8; 8] = b"CGBIND01";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PublisherBinding {
    pub(crate) root: FileIdentity,
    pub(crate) coordination: FileIdentity,
    pub(crate) data: [FileIdentity; 2],
    pub(crate) selector: FileIdentity,
    pub(crate) stream: Option<FileIdentity>,
    pub(crate) incarnation: [u8; 32],
}
