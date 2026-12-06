use sha2::{Digest, Sha256};

pub(in crate::storage::maintenance::legacy::association) fn checksum(bytes: &mut [u8]) {
    let end = bytes.len() - 32;
    let hash = Sha256::digest(&bytes[..end]);
    bytes[end..].copy_from_slice(&hash);
}
pub(in crate::storage::maintenance::legacy::association) fn valid_checksum(bytes: &[u8]) -> bool {
    let end = bytes.len() - 32;
    Sha256::digest(&bytes[..end]).as_slice() == &bytes[end..]
}
