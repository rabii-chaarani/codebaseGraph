use super::BLOCK;
use sha2::{Digest, Sha256};

pub(super) fn finish(bytes: &mut [u8; BLOCK]) {
    let hash = Sha256::digest(&bytes[..BLOCK - 32]);
    bytes[BLOCK - 32..].copy_from_slice(&hash);
}
pub(super) fn checked(bytes: &[u8; BLOCK], magic: &[u8; 8]) -> bool {
    &bytes[..8] == magic && bytes[BLOCK - 32..] == Sha256::digest(&bytes[..BLOCK - 32])[..]
}
