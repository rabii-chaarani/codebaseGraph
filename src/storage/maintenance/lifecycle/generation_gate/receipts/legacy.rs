use crate::storage::locks::FileIdentity;

use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;

mod decode;
mod encode;
pub(in crate::storage::maintenance) mod read;

pub(crate) use read::read_legacy_final;

#[derive(Clone, Copy)]
pub(crate) struct LegacyClosedFile {
    pub(crate) id: FileIdentity,
    pub(crate) len: u64,
    pub(crate) stamp_digest: [u8; 32],
}
#[derive(Clone, Copy)]
pub(crate) struct LegacyFinal {
    pub(crate) generation: [u8; 128],
    pub(crate) generation_len: u8,
    pub(crate) successor_id: [u8; 128],
    pub(crate) successor_len: u8,
    pub(crate) scope: RootOriginBinding,
    pub(crate) managed: FileIdentity,
    pub(crate) writer: FileIdentity,
    pub(crate) directory: FileIdentity,
    pub(crate) receipt: FileIdentity,
    pub(crate) lease: FileIdentity,
    pub(crate) family: FileIdentity,
    pub(crate) resource: FileIdentity,
    pub(crate) manifest_resource: FileIdentity,
    pub(crate) database: LegacyClosedFile,
    pub(crate) manifest: LegacyClosedFile,
    pub(crate) successor: FileIdentity,
    pub(crate) successor_origin: FileIdentity,
    pub(crate) successor_digest: [u8; 32],
    pub(crate) operation: [u8; 32],
    pub(crate) native_lock: Option<FileIdentity>,
}

pub(crate) const LEGACY_FINAL_NAME: &[u8] = b".generation-legacy-final";
