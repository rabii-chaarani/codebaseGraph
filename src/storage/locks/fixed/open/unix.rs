mod descriptor;
mod path;
pub(super) use path::encode_path;
mod snapshot;

use super::{FixedControlError, FixedControlKind, FixedControlProblem, FixedControlScratch};
use std::{ffi::CStr, fs::File};

pub(super) fn open(
    path: &CStr,
    kind: FixedControlKind,
    write: bool,
) -> Result<File, FixedControlError> {
    let before = snapshot::path_stat(path)?;
    let expected_type = match kind {
        FixedControlKind::File => libc::S_IFREG,
        FixedControlKind::Directory => libc::S_IFDIR,
    };
    snapshot::check_before(&before, expected_type)?;
    let file = descriptor::open_nofollow(path, write && kind == FixedControlKind::File)?;
    snapshot::verify_open(&file, path, &before, expected_type)?;
    Ok(file)
}
