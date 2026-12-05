mod read;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

pub(crate) use self::read::read_fixed_control;

use super::{FixedControlError, FixedControlKind, FixedControlProblem};
use crate::storage::locks::FixedControlScratch;
use std::{fs::File, path::Path};

/// Existing-only, no-follow leaf open. The absolute address remains borrowed;
/// no process CWD lookup, file/parent creation, repair or retirement occurs.
pub(crate) fn open_fixed_control(
    path: &Path,
    kind: FixedControlKind,
    write: bool,
    scratch: &mut FixedControlScratch,
) -> Result<File, FixedControlError> {
    if !path.is_absolute() {
        return Err(FixedControlProblem::InvalidPath.into());
    }
    #[cfg(unix)]
    return unix::open(path, kind, write, scratch);
    #[cfg(windows)]
    return windows::open(path, kind, write, scratch);
    #[cfg(not(any(unix, windows)))]
    Err(FixedControlProblem::WrongKind.into())
}
