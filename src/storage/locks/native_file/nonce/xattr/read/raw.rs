use super::{File, NAME};
use std::os::fd::AsRawFd;

pub(super) fn read(file: &File, nonce: &mut [u8; 32]) -> libc::ssize_t {
    #[cfg(target_os = "macos")]
    unsafe {
        libc::fgetxattr(
            file.as_raw_fd(),
            NAME.as_ptr(),
            nonce.as_mut_ptr().cast(),
            nonce.len(),
            0,
            0,
        )
    }
    #[cfg(target_os = "linux")]
    unsafe {
        libc::fgetxattr(
            file.as_raw_fd(),
            NAME.as_ptr(),
            nonce.as_mut_ptr().cast(),
            nonce.len(),
        )
    }
}
