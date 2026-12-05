use super::{CStr, File, FixedControlError};
use std::os::fd::FromRawFd;

pub(super) fn open_nofollow(path: &CStr, write: bool) -> Result<File, FixedControlError> {
    let access = if write { libc::O_RDWR } else { libc::O_RDONLY };
    let flags = access | libc::O_CLOEXEC | libc::O_NOFOLLOW | libc::O_NONBLOCK;
    // SAFETY: path is NUL-terminated for the call and no mode argument is required.
    let fd = unsafe { libc::open(path.as_ptr(), flags) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    // SAFETY: successful open returned a new uniquely owned descriptor.
    Ok(unsafe { File::from_raw_fd(fd) })
}
