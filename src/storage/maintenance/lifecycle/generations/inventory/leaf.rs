use crate::storage::locks::{FileIdentity, FixedFileStamp};

#[derive(Clone, Copy, Debug)]
pub(crate) struct GenerationLeaf {
    pub(crate) index: u8,

    pub(crate) payload: FileIdentity,
    pub(crate) byte_len: u64,

    pub(in crate::storage::maintenance::lifecycle::generations) stamp: FixedFileStamp,
}

mod access;
