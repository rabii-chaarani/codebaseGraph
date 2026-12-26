use sha2::{Digest, Sha256};

pub(in crate::storage::maintenance::legacy::stream) fn finish(b: &mut [u8]) {
    let end = b.len() - 32;
    let d = Sha256::digest(&b[..end]);
    b[end..].copy_from_slice(&d);
}
pub(in crate::storage::maintenance::legacy::stream) fn checked(b: &[u8]) -> bool {
    b.len() >= 32 && Sha256::digest(&b[..b.len() - 32])[..] == b[b.len() - 32..]
}
