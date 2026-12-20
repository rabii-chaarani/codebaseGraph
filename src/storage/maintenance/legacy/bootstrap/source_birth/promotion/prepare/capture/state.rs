use crate::storage::maintenance::missing_as_none;
mod capsule;

use super::{
    FixedControlError, FixedFileStamp, RootedDirectory, SourceCreationCapsule, SOURCE_CAPSULE_BYTES,
};
use crate::storage::locks::FixedControlKind as Kind;
use std::fs::File;
use std::path::Path;

pub(super) fn open(root: &RootedDirectory, path: &Path) -> Result<Option<File>, FixedControlError> {
    Ok(missing_as_none(root.open_readonly_file(
        path.file_name().unwrap().as_encoded_bytes(),
    ))?)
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
