use super::{FixedControlError, FixedControlProblem, FixedControlScratch};
use std::{ffi::CStr, path::Path};

pub(in crate::storage::locks::fixed::open) fn encode_path<'a>(
    path: &Path,
    scratch: &'a mut FixedControlScratch,
) -> Result<&'a CStr, FixedControlError> {
    let bytes = path.as_os_str().as_encoded_bytes();
    if bytes.contains(&0) {
        return Err(FixedControlProblem::InvalidPath.into());
    }
    if bytes.len() >= scratch.path.len() {
        return Err(FixedControlProblem::PathTooLong.into());
    }
    scratch.path[..bytes.len()].copy_from_slice(bytes);
    scratch.path[bytes.len()] = 0;
    // SAFETY: all input bytes were checked for NUL before appending the terminator.
    Ok(unsafe { CStr::from_bytes_with_nul_unchecked(&scratch.path[..=bytes.len()]) })
}
