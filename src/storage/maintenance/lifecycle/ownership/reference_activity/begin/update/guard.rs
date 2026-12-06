use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::LockedFile;

use super::super::super::super::{
    epoch_root_matches, invalid, read_reference_epoch, ReferenceEpoch,
};
use super::Guards;

pub(super) fn current(
    root: &Path,
    guards: &Guards,
    held_root_use: &LockedFile,
) -> Result<ReferenceEpoch, NativeError> {
    let epoch = read_reference_epoch(root)?;
    if !guards.activity.is_current()?
        || !guards.serial.is_current()?
        || !epoch_root_matches(root, &epoch.record, Some(held_root_use))?
    {
        return Err(invalid("reference_epoch_incarnation_changed"));
    }
    Ok(epoch)
}
