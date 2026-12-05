mod access;
mod handle;
mod path;

use super::{FixedControlError, FixedControlKind, FixedControlProblem, FixedControlScratch};
use crate::storage::locks::FixedFileStamp;
use std::{fs::File, path::Path};

pub(super) fn open(
    path: &Path,
    kind: FixedControlKind,
    write: bool,
    scratch: &mut FixedControlScratch,
) -> Result<File, FixedControlError> {
    let path = path::encode_path(path, scratch)?;
    let file = handle::open_existing(path, access::required_access(kind, write))?;
    FixedFileStamp::capture(&file, kind)?;
    Ok(file)
}
