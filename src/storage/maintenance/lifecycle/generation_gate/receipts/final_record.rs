use crate::storage::locks::FileIdentity;

mod decode;
mod encode;
pub(crate) mod format;
pub(crate) mod name;
pub(crate) mod read;
pub(crate) mod source;

#[derive(Clone, Copy)]
pub(crate) struct Final {
    pub(crate) generation: [u8; 128],
    pub(crate) generation_len: u8,
    pub(crate) managed: FileIdentity,
    pub(crate) directory: FileIdentity,
    pub(crate) origin: FileIdentity,
    pub(crate) origin_digest: [u8; 32],
    pub(crate) receipt: FileIdentity,
    pub(crate) successor: FileIdentity,
    pub(crate) successor_origin: FileIdentity,
    pub(crate) successor_id: [u8; 128],
    pub(crate) successor_len: u8,
    pub(crate) successor_digest: [u8; 32],
}
