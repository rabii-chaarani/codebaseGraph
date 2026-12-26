use std::fs::File;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::path_identity;

use super::super::super::super::{invalid, ReferenceEpoch, REFERENCE_EPOCH_FILE};
use super::Guards;

mod epoch_file;

pub(super) fn write(
    root: &Path,
    epoch: &ReferenceEpoch,
    guards: &Guards,
) -> Result<File, NativeError> {
    let path = root.join(REFERENCE_EPOCH_FILE);
    let file = epoch_file::write(&path, epoch)?;
    if path_identity(&path)? != epoch.file
        || !guards.activity.is_current()?
        || !guards.serial.is_current()?
    {
        return Err(invalid("reference_epoch_identity_changed"));
    }
    Ok(file)
}
