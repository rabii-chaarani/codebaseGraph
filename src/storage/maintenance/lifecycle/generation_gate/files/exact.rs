use std::fs::File;

use crate::error::NativeError;

use crate::storage::layout::generation::file_evidence::{recheck::recheck, stamp::stamp};

pub(crate) fn exact<const N: usize>(file: &File) -> Result<[u8; N], NativeError> {
    let before = stamp(file)?;
    if before.len() != N as u64 {
        return Err(NativeError::InvalidInput("generation_record_size".into()));
    }
    let bytes = crate::storage::maintenance::file_reads::from_start(file)?;
    recheck(before, file)?;
    Ok(bytes)
}
