use crate::storage::locks::FileIdentity;
use sha2::{Digest, Sha256};

pub(super) fn identity(bytes: &mut [u8], id: FileIdentity) {
    let (a, b) = id.fixed_words();
    bytes[..8].copy_from_slice(&a.to_le_bytes());
    bytes[8..16].copy_from_slice(&b.to_le_bytes());
}
pub(super) fn read_identity(bytes: &[u8]) -> FileIdentity {
    FileIdentity::from_fixed_words(
        u64::from_le_bytes(bytes[..8].try_into().unwrap()),
        u64::from_le_bytes(bytes[8..16].try_into().unwrap()),
    )
}

// Callers select constant-width fields from a typed frame.
pub(super) fn field<const N: usize>(bytes: &[u8], start: usize) -> [u8; N] {
    bytes[start..start + N].try_into().unwrap()
}

pub(super) fn seal(bytes: &mut [u8], digest_start: usize) {
    let (body, checksum) = bytes.split_at_mut(digest_start);
    checksum.copy_from_slice(&Sha256::digest(body));
}

pub(super) fn checksum_matches(bytes: &[u8], digest_start: usize) -> bool {
    let (body, checksum) = bytes.split_at(digest_start);
    Sha256::digest(body).as_slice() == checksum
}
