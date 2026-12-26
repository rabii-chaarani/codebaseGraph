use super::super::contents;
use super::{Digest, NativeError, Sha256};
use crate::storage::locks::{FixedControlKind, FixedFileStamp};
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;
use std::fs::File;

pub(super) fn hash(file: &File, hash: &mut Sha256) -> Result<(), NativeError> {
    let stamp =
        FixedFileStamp::capture(file, FixedControlKind::File).map_err(|_| invalid_control_io())?;
    if stamp.len() > 8 * 1024 * 1024 {
        return Err(invalid_control_io().into());
    }
    hash.update([1]);
    let (volume, index) = stamp.identity().fixed_words();
    hash.update(volume.to_le_bytes());
    hash.update(index.to_le_bytes());
    hash.update(stamp.len().to_le_bytes());
    contents::hash(file, stamp.len(), hash)?;
    stamp.recheck(file).map_err(|_| invalid_control_io())?;
    Ok(())
}
