mod capsule;

use super::{
    FixedControlError, FixedFileStamp, RootedDirectory, SourceCreationCapsule, SOURCE_CAPSULE_BYTES,
};
use crate::storage::locks::FixedControlKind as Kind;
use std::fs::File;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn open(root: &RootedDirectory, path: &Path) -> Result<Option<File>, FixedControlError> {
    match root.open_readonly_file(path.file_name().unwrap().as_encoded_bytes()) {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn verify(
    root: &RootedDirectory,
    state: &File,
    capsule: &SourceCreationCapsule,
    image: &[u8; SOURCE_CAPSULE_BYTES],
) -> Result<FixedFileStamp, FixedControlError> {
    let stamp = FixedFileStamp::capture(state, Kind::File)?;
    capsule::verify(root, state, &capsule.permission.job, image)?;
    Ok(stamp)
}
