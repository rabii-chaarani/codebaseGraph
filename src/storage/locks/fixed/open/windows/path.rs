use super::{FixedControlError, FixedControlProblem, FixedControlScratch};
use std::{os::windows::ffi::OsStrExt, path::Path};

pub(in crate::storage::locks::fixed::open) struct EncodedPath<'a>(&'a [u16]);

impl EncodedPath<'_> {
    pub(super) fn as_ptr(&self) -> *const u16 {
        self.0.as_ptr()
    }
}

pub(in crate::storage::locks::fixed::open) fn encode_path<'a>(
    path: &Path,
    scratch: &'a mut FixedControlScratch,
) -> Result<EncodedPath<'a>, FixedControlError> {
    let mut len = 0;
    for unit in path.as_os_str().encode_wide() {
        if unit == 0 {
            return Err(FixedControlError::Invalid(FixedControlProblem::InvalidPath));
        }
        if len + 1 >= scratch.path.len() {
            return Err(FixedControlError::Invalid(FixedControlProblem::PathTooLong));
        }
        scratch.path[len] = unit;
        len += 1;
    }
    scratch.path[len] = 0;
    Ok(EncodedPath(&scratch.path[..=len]))
}
