use super::{recheck::recheck, stable::stamp};
use crate::error::NativeError;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn read_exact<const N: usize>(
    file: &File,
) -> Result<[u8; N], NativeError> {
    let before = stamp(file)?;
    if before.len() != N as u64 {
        return Err(NativeError::InvalidInput(
            "artifact_origin_control_size".into(),
        ));
    }
    let mut cursor = file;
    cursor.seek(SeekFrom::Start(0))?;
    let mut bytes = [0; N];
    cursor.read_exact(&mut bytes)?;
    recheck(before, file)?;
    Ok(bytes)
}
