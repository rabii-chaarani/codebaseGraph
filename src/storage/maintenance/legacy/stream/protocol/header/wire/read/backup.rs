use super::super::super::geometry::CURSOR_BYTES;

mod decode;

/// Validated stream fields retained by backup preparation and restart.
pub(in crate::storage::maintenance) struct BackupProgress {
    pub(in crate::storage::maintenance) cursor: [u8; CURSOR_BYTES],
    pub(in crate::storage::maintenance) committed_end: u64,
    pub(in crate::storage::maintenance) done: bool,
}
