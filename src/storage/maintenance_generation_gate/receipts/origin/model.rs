use super::leaf::{BoundLeaf, PAYLOADS};
use super::owner::OriginOwner;
use super::scope::GenerationOriginScope;
use crate::storage::locks::FileIdentity;

#[derive(Clone, Copy)]
pub(crate) struct Origin {
    pub(crate) generation: [u8; 128],
    pub(crate) generation_len: u8,
    pub(crate) scope: GenerationOriginScope,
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

impl Origin {
    pub(crate) fn owner(&self) -> OriginOwner {
        OriginOwner {
            managed: self.managed,
            scope: self.scope,
            writer: self.writer,
        }
    }
}
