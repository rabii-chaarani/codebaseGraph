use crate::storage::locks::FileIdentity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BoundLeaf {
    pub(crate) id: FileIdentity,
    pub(crate) len: u64,
    pub(crate) hash: [u8; 32],
    pub(crate) stamp_digest: [u8; 32],
}
