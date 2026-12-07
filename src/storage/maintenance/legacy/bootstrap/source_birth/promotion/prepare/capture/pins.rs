use super::{Capture, FixedControlError, FixedFileStamp, RootedDirectory};
use crate::storage::locks::FixedControlKind as Kind;
use std::fs::File;
use std::path::PathBuf;

pub(super) fn read(
    root: &RootedDirectory,
    paths: &[PathBuf; 3],
    state: File,
    state_stamp: FixedFileStamp,
) -> Result<Capture, FixedControlError> {
    let gate = root.open_readonly_file(paths[0].file_name().unwrap().as_encoded_bytes())?;
    let owner = root.open_readonly_file(paths[2].file_name().unwrap().as_encoded_bytes())?;
    let gate_stamp = FixedFileStamp::capture(&gate, Kind::File)?;
    let owner_stamp = FixedFileStamp::capture(&owner, Kind::File)?;
    Ok(Capture {
        state,
        gate,
        owner,
        state_stamp,
        gate_stamp,
        owner_stamp,
    })
}
