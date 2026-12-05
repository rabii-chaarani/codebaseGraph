use sha2::{Digest, Sha256};

pub(in crate::storage::maintenance_generation_gate) fn matches(image: &[u8]) -> bool {
    let (payload, checksum) = image.split_at(image.len() - 32);
    Sha256::digest(payload).as_slice() == checksum
}
