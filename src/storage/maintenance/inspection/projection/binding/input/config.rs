mod root;

pub(super) use self::root::checked_root;

use super::{File, FixedControlScratch, ProjectionFailure};
use crate::storage::locks::{open_fixed_control, FixedControlError, FixedControlKind};
use std::{io, path::Path};

pub(super) fn open(
    path: &Path,
    optional: bool,
    scratch: &mut FixedControlScratch,
) -> Result<Option<File>, ProjectionFailure> {
    match open_fixed_control(path, FixedControlKind::File, false, scratch) {
        Ok(file) => Ok(Some(file)),
        Err(FixedControlError::Io(error))
            if error.kind() == io::ErrorKind::NotFound && optional =>
        {
            Ok(None)
        }
        _ => Err(ProjectionFailure::Changed),
    }
}
