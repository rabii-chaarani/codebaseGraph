use super::{io, RootedDirectory};
use std::os::fd::AsRawFd;

pub(super) fn unlink(
    root: &RootedDirectory,
    native: &[u8; 256],
    directory: bool,
) -> io::Result<()> {
    // SAFETY: retained actual parent FD + validated basename; the kernel
    // enforces emptiness for directory removal at this instant.
    let result = unsafe {
        libc::unlinkat(
            root.directory.as_raw_fd(),
            native.as_ptr().cast(),
            if directory { libc::AT_REMOVEDIR } else { 0 },
        )
    };
    if result != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}
