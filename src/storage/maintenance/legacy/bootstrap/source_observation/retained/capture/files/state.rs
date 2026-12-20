use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::missing_as_none;
use std::fs::File;

pub(super) fn open(root: &RootedDirectory, name: &[u8]) -> Result<Option<File>, FixedControlError> {
    Ok(missing_as_none(root.open_readonly_file(name))?)
}
