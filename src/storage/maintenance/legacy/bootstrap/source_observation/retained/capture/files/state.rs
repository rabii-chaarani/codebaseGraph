use crate::storage::locks::{FixedControlError, RootedDirectory};
use std::fs::File;
use std::io::ErrorKind;

pub(super) fn open(root: &RootedDirectory, name: &[u8]) -> Result<Option<File>, FixedControlError> {
    match root.open_readonly_file(name) {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}
