use super::{count::PAYLOADS, leaf::BoundLeaf};
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;

#[derive(Clone, Copy)]
pub(crate) struct Origin {
    pub(crate) generation: [u8; 128],
    pub(crate) generation_len: u8,
    pub(crate) scope: RootOriginBinding,
    pub(crate) managed: FileIdentity,
    pub(crate) writer: FileIdentity,
    pub(crate) directory: FileIdentity,
    pub(crate) receipt: FileIdentity,
    pub(crate) operation: [u8; 32],
    pub(crate) lease: FileIdentity,
    pub(crate) family: FileIdentity,
    pub(crate) resource: FileIdentity,
    pub(crate) manifest_resource: FileIdentity,
    pub(crate) native_lock: Option<FileIdentity>,
    pub(crate) leaves: [Option<BoundLeaf>; PAYLOADS],
}

mod binding;
