mod read;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;
#[cfg(unix)]
use unix as platform;
#[cfg(windows)]
use windows as platform;

pub(crate) use self::read::read_fixed_control;

use super::*;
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
    #[cfg(any(unix, windows))]
    {
        let encoded = platform::encode_path(path, scratch)?;
        platform::open(encoded, kind, write)
    }
    #[cfg(not(any(unix, windows)))]
    Err(FixedControlProblem::WrongKind.into())
}
