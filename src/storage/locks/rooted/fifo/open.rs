mod verify;

use super::name::checked_fifo_name;
use crate::storage::locks::{rooted::RootedDirectory, FileIdentity};
use std::{
    fs::File,
    io,
    os::fd::{AsRawFd, FromRawFd},
};

impl RootedDirectory {
    /// The only hardlinked class admitted by cleanup: a real containment FIFO
    /// and its private creation pin. Regular payloads still require one link.
    pub(crate) fn open_pinned_fifo(
        &self,
        name: &[u8],
        expected: FileIdentity,
        links: u64,
    ) -> io::Result<File> {
        let native = checked_fifo_name(name)?;
        if !matches!(links, 1 | 2) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let file = open_fifo(&self.directory, &native)?;
        verify::verify_fifo(&file, expected, links)?;
        Ok(file)
    }
}

pub(super) fn open_fifo(parent: &File, native: &[u8; 256]) -> io::Result<File> {
    // SAFETY: retained actual parent, one validated basename, nonblocking
    // read prevents waiting for a writer and NOFOLLOW rejects substitution.
    let fd = unsafe {
        libc::openat(
            parent.as_raw_fd(),
            native.as_ptr().cast(),
            libc::O_RDONLY | libc::O_NONBLOCK | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: successful openat returned this uniquely owned descriptor.
    Ok(unsafe { File::from_raw_fd(fd) })
}
