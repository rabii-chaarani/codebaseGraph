use sha2::{Digest, Sha256};

pub(in crate::storage::maintenance_generation_gate) fn write(image: &mut [u8]) {
    let (payload, checksum) = image.split_at_mut(image.len() - 32);
    checksum.copy_from_slice(&Sha256::digest(payload));
}
