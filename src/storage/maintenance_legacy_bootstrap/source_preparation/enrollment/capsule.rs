use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance_legacy_guard::{read_creation_capsule, SourceCreationCapsule};
use std::fs::File;
use std::io::{self, ErrorKind};

pub(super) fn read(
    root: &RootedDirectory,
    state: io::Result<File>,
) -> Result<Option<SourceCreationCapsule>, FixedControlError> {
    match state {
        Ok(file) => read_creation_capsule(root, &file),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}
