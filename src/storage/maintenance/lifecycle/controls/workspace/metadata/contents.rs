use crate::error::NativeError;
use crate::storage::locks::read_fixed_range;
use sha2::{Digest, Sha256};
use std::fs::File;

pub(in super::super) fn hash(file: &File, len: u64, hash: &mut Sha256) -> Result<(), NativeError> {
    let mut bytes = [0u8; 8192];
    let mut offset = 0u64;
    while offset < len {
        let count = (len - offset).min(bytes.len() as u64) as usize;
        read_fixed_range(file, offset, &mut bytes[..count])?;
        hash.update(&bytes[..count]);
        offset += count as u64;
    }
    Ok(())
}
