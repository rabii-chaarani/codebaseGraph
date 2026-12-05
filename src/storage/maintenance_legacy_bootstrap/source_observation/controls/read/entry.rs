use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind, FixedControlScratch,
};
use std::fs::File;
use std::path::Path;

pub(super) fn open(
    path: &Path,
    kind: FixedControlKind,
    scratch: &mut FixedControlScratch,
) -> Result<Option<File>, FixedControlError> {
    match open_fixed_control(path, kind, false, scratch) {
        Ok(file) => Ok(Some(file)),
        Err(FixedControlError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}
