mod compare;

use super::{CStr, File, FixedControlError, FixedControlProblem};
use std::os::fd::AsRawFd;

pub(super) fn path_stat(path: &CStr) -> Result<libc::stat, FixedControlError> {
    // SAFETY: path is a NUL-terminated C string and stat is writable native POD.
    let mut metadata: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::lstat(path.as_ptr(), &mut metadata) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(metadata)
}

fn file_stat(file: &File) -> Result<libc::stat, FixedControlError> {
    // SAFETY: File supplies a live descriptor and stat is writable native POD.
    let mut metadata: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(file.as_raw_fd(), &mut metadata) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(metadata)
}

pub(super) fn check_before(
    metadata: &libc::stat,
    expected_type: libc::mode_t,
) -> Result<(), FixedControlError> {
    let kind = metadata.st_mode & libc::S_IFMT;
    if kind == libc::S_IFLNK {
        return Err(FixedControlProblem::Aliased.into());
    }
    if kind != expected_type {
        return Err(FixedControlProblem::WrongKind.into());
    }
    Ok(())
}

pub(super) fn verify_open(
    file: &File,
    path: &CStr,
    before: &libc::stat,
    expected_type: libc::mode_t,
) -> Result<(), FixedControlError> {
    let opened = file_stat(file)?;
    let after = path_stat(path)?;
    compare::verify(before, &opened, &after, expected_type)
}
