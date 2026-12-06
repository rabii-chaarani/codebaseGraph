use super::NativeError;
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance_controls::{invalid_control_io, workspace::metadata::contents};
use sha2::{Digest, Sha256};
use std::fs::File;

pub(super) fn verify(
    file: &File,
    stamp: FixedFileStamp,
    accepted: u64,
    expected: [u8; 32],
) -> Result<[u8; 32], NativeError> {
    let mut actual = Sha256::new();
    contents::hash(file, accepted, &mut actual)?;
    stamp.recheck(file).map_err(|_| invalid_control_io())?;
    let digest: [u8; 32] = actual.finalize().into();
    if digest != expected {
        return Err(invalid_control_io().into());
    }
    Ok(digest)
}
