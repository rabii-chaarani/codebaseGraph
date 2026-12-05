use crate::storage::locks::FileIdentity;

pub(crate) const PAYLOADS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BoundLeaf {
    pub(crate) id: FileIdentity,
    pub(crate) len: u64,
    pub(crate) hash: [u8; 32],
    pub(crate) stamp_digest: [u8; 32],
}
