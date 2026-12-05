use super::{io, RootedDirectory};
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "linux"))]
use std::os::fd::AsRawFd;

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(super) fn rename(
    source: &RootedDirectory,
    source_name: &[u8; 256],
    destination: &RootedDirectory,
    target_name: &[u8; 256],
) -> io::Result<libc::c_int> {
    // SAFETY: both retained directory FDs and fixed NUL basenames live
    // through the native atomic exclusive-destination rename.
    Ok(unsafe {
        libc::renameatx_np(
            source.directory.as_raw_fd(),
            source_name.as_ptr().cast(),
            destination.directory.as_raw_fd(),
            target_name.as_ptr().cast(),
            libc::RENAME_EXCL,
        )
    })
}

#[cfg(target_os = "linux")]
pub(super) fn rename(
    source: &RootedDirectory,
    source_name: &[u8; 256],
    destination: &RootedDirectory,
    target_name: &[u8; 256],
) -> io::Result<libc::c_int> {
    // SAFETY: same anchored arguments; RENAME_NOREPLACE never overwrites.
    Ok(unsafe {
        libc::renameat2(
            source.directory.as_raw_fd(),
            source_name.as_ptr().cast(),
            destination.directory.as_raw_fd(),
            target_name.as_ptr().cast(),
            libc::RENAME_NOREPLACE,
        )
    })
}

#[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "linux")))]
pub(super) fn rename(
    source: &RootedDirectory,
    source_name: &[u8; 256],
    destination: &RootedDirectory,
    target_name: &[u8; 256],
) -> io::Result<libc::c_int> {
    let _ = (source, source_name, destination, target_name);
    Err(io::ErrorKind::Unsupported.into())
}
