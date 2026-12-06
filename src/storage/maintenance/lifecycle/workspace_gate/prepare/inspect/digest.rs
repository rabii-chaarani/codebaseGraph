use sha2::{Digest, Sha256};

use crate::storage::locks::{
    read_fixed_range, FixedControlError, FixedControlKind, FixedFileStamp,
};

use super::super::super::errors::fixed_invalid;

pub(super) fn file_digest(
    file: &std::fs::File,
) -> Result<([u8; 32], FixedFileStamp), FixedControlError> {
    let stamp = FixedFileStamp::capture(file, FixedControlKind::File)?;
    if stamp.len() > 8 * 1024 * 1024 {
        return Err(fixed_invalid());
    }
    let mut hash = Sha256::new();
    let mut bytes = [0u8; 8192];
    let mut offset = 0;
    while offset < stamp.len() {
        let count = (stamp.len() - offset).min(bytes.len() as u64) as usize;
        read_fixed_range(file, offset, &mut bytes[..count])?;
        hash.update(&bytes[..count]);
        offset += count as u64;
    }
    stamp.recheck(file)?;
    Ok((hash.finalize().into(), stamp))
}
