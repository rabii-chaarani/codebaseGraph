mod decode;
mod encode;

use super::{FileIdentity, Ledger};
use crate::storage::maintenance_ownership::legacy_coverage::{BYTES, COUNT};
use sha2::{Digest, Sha256};

fn put(b: &mut [u8], id: FileIdentity) {
    let (a, c) = id.fixed_words();
    b[..8].copy_from_slice(&a.to_le_bytes());
    b[8..16].copy_from_slice(&c.to_le_bytes());
}
fn get(b: &[u8]) -> FileIdentity {
    FileIdentity::from_fixed_words(
        u64::from_le_bytes(b[..8].try_into().unwrap()),
        u64::from_le_bytes(b[8..16].try_into().unwrap()),
    )
}
