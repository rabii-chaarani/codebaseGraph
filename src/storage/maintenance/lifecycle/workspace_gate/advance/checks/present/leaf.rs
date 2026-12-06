use std::io::ErrorKind;

use crate::storage::locks::{FixedControlError, FixedFileStamp, RootedDirectory};

use super::super::super::super::errors::fixed_invalid;

pub(super) fn check(
    root: &RootedDirectory,
    name: &[u8],
    observed: Option<FixedFileStamp>,
) -> Result<(), FixedControlError> {
    match (root.open_readonly_file(name), observed) {
        (Ok(file), Some(stamp)) => stamp.recheck(&file),
        (Err(error), None) if error.kind() == ErrorKind::NotFound => Ok(()),
        (Err(error), _) => Err(error.into()),
        _ => Err(fixed_invalid()),
    }
}
