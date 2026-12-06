use crate::storage::inventory::DirectPair;
use sha2::{Digest, Sha256};

pub(super) fn encode(pair: &DirectPair) -> [u8; 64] {
    let mut hash = Sha256::new();
    hash.update(pair.database.as_os_str().as_encoded_bytes());
    hash.update([0]);
    hash.update(pair.manifest.as_os_str().as_encoded_bytes());
    let mut key = [0; 64];
    let digits = b"0123456789abcdef";
    for (index, byte) in hash.finalize().iter().enumerate() {
        key[2 * index] = digits[(byte >> 4) as usize];
        key[2 * index + 1] = digits[(byte & 15) as usize];
    }
    key
}
