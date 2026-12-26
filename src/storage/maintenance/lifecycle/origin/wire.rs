pub(super) use crate::storage::locks::identity_wire::{
    decode as read_identity, encode as identity,
};
use sha2::{Digest, Sha256};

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
