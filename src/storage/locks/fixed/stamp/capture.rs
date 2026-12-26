#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use super::FileIdentity;
use super::{File, FixedControlError, FixedControlKind, FixedControlProblem, FixedFileStamp};

impl FixedFileStamp {
    pub(crate) fn capture(file: &File, kind: FixedControlKind) -> Result<Self, FixedControlError> {
        #[cfg(not(any(unix, windows)))]
        return Err(FixedControlError::Invalid(FixedControlProblem::WrongKind));
        #[cfg(unix)]
        let stamp = unix::capture(file)?;
        #[cfg(windows)]
        let stamp = windows::capture(file)?;
        #[cfg(any(unix, windows))]
        {
            if stamp.kind != kind {
                return Err(FixedControlError::Invalid(FixedControlProblem::WrongKind));
            }
            if kind == FixedControlKind::File && stamp.links != 1 {
                return Err(FixedControlError::Invalid(FixedControlProblem::Aliased));
            }
            Ok(stamp)
        }
    }
}

impl FixedFileStamp {
    pub(crate) fn identity(&self) -> FileIdentity {
        self.identity
    }
    pub(crate) fn len(&self) -> u64 {
        self.len
    }
}
