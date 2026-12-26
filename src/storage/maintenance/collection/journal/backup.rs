mod decode;
mod encode;

use crate::storage::locks::{FileIdentity, FixedFileStamp};

/// Fixed restore intent facts. Construction/decoding grants no source or
/// destination authority; the backup adapter must rejoin the actual association.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BackupRestoreRecord {
    pub(crate) stage: u8,
    pub(crate) source_epoch: u64,
    pub(crate) root: FileIdentity,
    pub(crate) shard: FileIdentity,
    pub(crate) source: FileIdentity,
    pub(crate) payload: FixedFileStamp,
    pub(crate) digest: [u8; 32],
    pub(crate) destination: FileIdentity,
    pub(crate) operation: [u8; 32],
    pub(crate) name: [u8; 128],
    pub(crate) name_len: u8,
}
