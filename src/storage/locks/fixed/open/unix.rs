mod descriptor;
mod path;
mod snapshot;

use super::{FixedControlError, FixedControlKind, FixedControlProblem, FixedControlScratch};
use std::{ffi::CStr, fs::File, path::Path};

pub(super) fn open(
    path: &Path,
    kind: FixedControlKind,
    write: bool,
    scratch: &mut FixedControlScratch,
) -> Result<File, FixedControlError> {
    let path = path::encode_path(path, scratch)?;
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
