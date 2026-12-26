#[cfg(target_os = "linux")]
use libc::{renameat2 as rename_exclusive, RENAME_NOREPLACE as EXCLUSIVE};
#[cfg(any(target_os = "macos", target_os = "ios"))]
use libc::{renameatx_np as rename_exclusive, RENAME_EXCL as EXCLUSIVE};

use super::{io, RootedDirectory};
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "linux"))]
use std::os::fd::AsRawFd;

pub(super) fn rename(
    source: &RootedDirectory,
    source_name: &[u8; 256],
    destination: &RootedDirectory,
    target_name: &[u8; 256],
) -> io::Result<libc::c_int> {
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "linux"))]
    {
        // SAFETY: both retained directory FDs and fixed NUL basenames live
        // through the native atomic exclusive-destination rename.
        Ok(unsafe {
            rename_exclusive(
                source.directory.as_raw_fd(),
                source_name.as_ptr().cast(),
                destination.directory.as_raw_fd(),
                target_name.as_ptr().cast(),
                EXCLUSIVE,
            )
        })
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "linux")))]
    {
        let _ = (source, source_name, destination, target_name);
        Err(io::ErrorKind::Unsupported.into())
    }
}
