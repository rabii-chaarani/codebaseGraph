use super::{CleanupMemory, File, FixedControlError, FixedFileStamp};
use crate::storage::maintenance::legacy::generations_engine::invalid;
use sha2::{Digest, Sha256};
use std::io::{Read, Seek, SeekFrom};

#[inline(never)]
pub(in super::super) fn hash(
    file: &mut File,
    stamp: FixedFileStamp,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<[u8; 32], FixedControlError> {
    let mut bytes = memory
        .reserve(4096)
        .map_err(FixedControlError::Resource)?
        .bytes(4096)
        .map_err(FixedControlError::Resource)?;
    file.seek(SeekFrom::Start(0))?;
    let mut digest = Sha256::new();
    let mut remaining = stamp.len();
    while remaining != 0 {
        if cancel() {
            return Err(invalid());
        }
        let size = remaining.min(4096) as usize;
        file.read_exact(&mut bytes.as_mut_slice()[..size])?;
        digest.update(&bytes.as_slice()[..size]);
        remaining -= size as u64;
    }
    stamp.recheck(file)?;
    Ok(digest.finalize().into())
}
