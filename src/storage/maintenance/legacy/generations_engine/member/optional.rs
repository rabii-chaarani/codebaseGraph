use crate::storage::locks::{FixedControlError, RootedDirectory};
use std::fs::File;
pub(in crate::storage::maintenance::legacy::generations_engine) fn optional_file(
    root: &RootedDirectory,
    name: &[u8],
) -> Result<Option<File>, FixedControlError> {
    match root.open_readonly_file(name) {
        Ok(file) => Ok(Some(file)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}
