use super::{recheck::recheck, stable::stamp};
use crate::error::NativeError;
use std::fs::File;

pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn read_exact<const N: usize>(
    file: &File,
) -> Result<[u8; N], NativeError> {
    let before = stamp(file)?;
    if before.len() != N as u64 {
        return Err(NativeError::InvalidInput(
            "artifact_origin_control_size".into(),
        ));
    }
    let bytes = crate::storage::maintenance::file_reads::from_start(file)?;
    recheck(before, file)?;
    Ok(bytes)
}
