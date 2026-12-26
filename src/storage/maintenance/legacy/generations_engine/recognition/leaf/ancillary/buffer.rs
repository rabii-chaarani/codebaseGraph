use super::{invalid, CleanupMemory, File, FixedControlError, FixedFileStamp};
use crate::storage::maintenance::collection::budget::ReservedBytes;
use std::io::{Read, Seek, SeekFrom};

pub(super) fn read(
    file: &mut File,
    stamp: FixedFileStamp,
    memory: &CleanupMemory,
) -> Result<ReservedBytes, FixedControlError> {
    if stamp.len() > 16384 {
        return Err(invalid());
    }
    let len = stamp.len() as usize;
    let mut bytes = memory
        .reserve(len + 32768)
        .map_err(FixedControlError::Resource)?
        .bytes(len)
        .map_err(FixedControlError::Resource)?;
    file.seek(SeekFrom::Start(0))?;
    file.read_exact(bytes.as_mut_slice())?;
    Ok(bytes)
}
