use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;

use crate::error::NativeError;

use super::super::super::super::super::encode_reference_epoch;
use super::ReferenceEpoch;

mod pinned;

pub(super) fn write(path: &Path, epoch: &ReferenceEpoch) -> Result<File, NativeError> {
    let mut file = pinned::open(path, epoch.file)?;
    file.seek(SeekFrom::Start(0))?;
    file.write_all(&encode_reference_epoch(&epoch.record)?)?;
    file.sync_all()?;
    Ok(file)
}
