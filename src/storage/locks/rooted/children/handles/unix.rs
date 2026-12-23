mod flags;

use super::{io, File, RelativeOpen};
use std::os::fd::{AsRawFd, FromRawFd};

pub(super) fn open(parent: &File, native: &[u8; 256], options: RelativeOpen) -> io::Result<File> {
    let _ = options.delete;
    if options.create && options.directory {
        // SAFETY: retained actual parent FD and one validated basename.
        if unsafe { libc::mkdirat(parent.as_raw_fd(), native.as_ptr().cast(), 0o700) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }

    let flags = flags::open_flags(options);
    // The kernel applies the caller's umask. Private controls stay owner-only.
    let mode = match options.access {
        super::Access::Database => 0o644,
        _ => 0o600,
    };
    // SAFETY: actual directory FD is retained; native name is one
    // validated NUL-terminated basename with no separators/traversal.
    let fd = unsafe { libc::openat(parent.as_raw_fd(), native.as_ptr().cast(), flags, mode) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: successful openat returned a uniquely owned descriptor.
    Ok(unsafe { File::from_raw_fd(fd) })
}
