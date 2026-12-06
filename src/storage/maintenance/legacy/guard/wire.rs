use crate::storage::locks::FileIdentity;
use sha2::{Digest, Sha256};

pub(in crate::storage) fn id(out: &mut [u8], v: FileIdentity) {
    let (a, b) = v.fixed_words();
    out[..8].copy_from_slice(&a.to_le_bytes());
    out[8..16].copy_from_slice(&b.to_le_bytes());
}
pub(in crate::storage) fn read_id(bytes: &[u8]) -> FileIdentity {
    FileIdentity::from_fixed_words(
        u64::from_le_bytes(bytes[..8].try_into().unwrap()),
        u64::from_le_bytes(bytes[8..16].try_into().unwrap()),
    )
}
pub(in crate::storage) fn checksum(bytes: &mut [u8]) {
    let end = bytes.len() - 32;
    let hash = Sha256::digest(&bytes[..end]);
    bytes[end..].copy_from_slice(&hash);
}
pub(in crate::storage) fn checked(bytes: &[u8]) -> bool {
    let end = bytes.len() - 32;
    Sha256::digest(&bytes[..end])[..] == bytes[end..]
}
pub(in crate::storage) fn component(bytes: &[u8]) -> bool {
    !bytes.is_empty()
        && bytes.len() <= 255
        && bytes != b"."
        && bytes != b".."
        && !bytes.iter().any(|b| matches!(b, 0 | b'/' | b'\\'))
}

pub(super) fn field<const N: usize>(bytes: &[u8], start: usize) -> [u8; N] {
    bytes[start..start + N].try_into().unwrap()
}
