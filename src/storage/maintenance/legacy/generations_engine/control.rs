use super::LegacyNativeScope;
use crate::storage::locks::{FileIdentity, FixedFileStamp};
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
use crate::storage::maintenance::legacy::stream::CURSOR_BYTES;

pub(super) mod codec;
pub(super) mod prepare;
pub(super) mod update;

const MAGIC: &[u8; 8] = b"CGLGEN01";
const BYTES: usize = 2048;

/// Durable cursor for the selected native member and its one custody frame.
pub(super) struct Control {
    pub(super) mode: LegacyNativeScope,
    pub(super) stage: u8,
    pub(super) cache_started: bool,
    pub(super) index: u16,
    pub(super) source: LegacyClosedVersion,
    pub(super) member: [u8; 128],
    pub(super) member_len: u8,
    pub(super) offset: u64,
    pub(super) frame: [u8; 32],
    pub(super) key: [u8; 32],
    pub(super) stamp: Option<FixedFileStamp>,
    pub(super) digest: [u8; 32],
    pub(super) parent: Option<FileIdentity>,
    pub(super) directory: Option<FileIdentity>,
    pub(super) cursor: [u8; CURSOR_BYTES],
}

impl Control {
    fn is_reset(&self) -> bool {
        self.stage == super::RESET
    }
}
