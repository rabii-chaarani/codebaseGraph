mod encode;
mod parse;

/// Only the exact historical producer spelling is recognized. A name is an
/// address, never origin, association or loader usability evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BackupAddress {
    key: [u8; 32],
    name: [u8; 255],
    len: u8,
}
impl BackupAddress {
    pub(crate) fn key(&self) -> [u8; 32] {
        self.key
    }
}
