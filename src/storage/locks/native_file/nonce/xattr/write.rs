use super::{File, NAME};
use std::{io, os::fd::AsRawFd};

pub(super) fn store(file: &File, bytes: &[u8], flags: libc::c_int) -> io::Result<()> {
    #[cfg(target_os = "macos")]
    let result = unsafe {
        libc::fsetxattr(
            file.as_raw_fd(),
            NAME.as_ptr(),
            bytes.as_ptr().cast(),
            bytes.len(),
            0,
            flags,
        )
    };
    #[cfg(target_os = "linux")]
    let result = unsafe {
        libc::fsetxattr(
            file.as_raw_fd(),
            NAME.as_ptr(),
            bytes.as_ptr().cast(),
            bytes.len(),
            flags,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
