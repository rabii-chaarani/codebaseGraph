mod access;
mod handle;
mod path;
pub(super) use path::encode_path;

use super::{FixedControlError, FixedControlKind, FixedControlProblem, FixedControlScratch};
use crate::storage::locks::FixedFileStamp;
use std::fs::File;

pub(super) fn open(
    path: path::EncodedPath<'_>,
    kind: FixedControlKind,
    write: bool,
) -> Result<File, FixedControlError> {
    let file = handle::open_existing(path, access::required_access(kind, write))?;
    FixedFileStamp::capture(&file, kind)?;
    Ok(file)
}
