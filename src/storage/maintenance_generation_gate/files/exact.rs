use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use crate::error::NativeError;

use crate::storage::maintenance_generation_gate::files::{recheck::recheck, stamp::stamp};

pub(crate) fn exact<const N: usize>(file: &File) -> Result<[u8; N], NativeError> {
    let before = stamp(file)?;
    if before.len() != N as u64 {
        return Err(NativeError::InvalidInput("generation_record_size".into()));
    }
    let mut cursor = file;
    cursor.seek(SeekFrom::Start(0))?;
    let mut bytes = [0; N];
    cursor.read_exact(&mut bytes)?;
    recheck(before, file)?;
    Ok(bytes)
}
