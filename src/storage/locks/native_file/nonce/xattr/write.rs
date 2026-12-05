use super::{File, NAME};
use std::{io, os::fd::AsRawFd};

pub(super) fn store(file: &File, nonce: &[u8; 32], flags: libc::c_int) -> io::Result<()> {
    #[cfg(target_os = "macos")]
    let result = unsafe {
        libc::fsetxattr(
            file.as_raw_fd(),
            NAME.as_ptr(),
            nonce.as_ptr().cast(),
            nonce.len(),
            0,
            flags,
        )
    };
    #[cfg(target_os = "linux")]
    let result = unsafe {
        libc::fsetxattr(
            file.as_raw_fd(),
            NAME.as_ptr(),
            nonce.as_ptr().cast(),
            nonce.len(),
            flags,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
