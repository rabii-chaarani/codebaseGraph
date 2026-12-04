use super::{checked_relative_name, native_io, RootedDirectory};
use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity};
use std::fs::File;

/// Minted only by this module's successful mkfifoat event.
pub(crate) struct CreatedContainmentFifo {
    file: File,
}
impl CreatedContainmentFifo {
    pub(crate) fn file(&self) -> &File {
        &self.file
    }
}

/// Minted only after the fresh FIFO hardlink and both namespace flushes.
pub(crate) struct CreatedFifoPin {
    file: File,
}
impl CreatedFifoPin {
    pub(crate) fn identity(&self) -> Result<FileIdentity, NativeError> {
        file_identity(&self.file)
    }
}

fn checked_fifo_name(name: &[u8]) -> std::io::Result<[u8; 256]> {
    if name != b"writers.fifo"
        && !(name.len() == 69
            && &name[..5] == b"fifo-"
            && name[5..]
                .iter()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b)))
    {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    checked_relative_name(name)
}

impl RootedDirectory {
    /// The only hardlinked class admitted by cleanup: a real containment FIFO
    /// and its private creation pin. Regular payloads still require one link.
    pub(crate) fn open_pinned_fifo(
        &self,
        name: &[u8],
        expected: FileIdentity,
        links: u64,
    ) -> std::io::Result<File> {
        use std::os::{
            fd::{AsRawFd, FromRawFd},
            unix::fs::{FileTypeExt, MetadataExt},
        };
        let native = checked_fifo_name(name)?;
        if !matches!(links, 1 | 2) {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        // SAFETY: retained actual parent, one validated basename, nonblocking
        // read prevents waiting for a writer and NOFOLLOW rejects substitution.
        let fd = unsafe {
            libc::openat(
                self.directory.as_raw_fd(),
                native.as_ptr().cast(),
                libc::O_RDONLY | libc::O_NONBLOCK | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            )
        };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: successful openat returned this uniquely owned descriptor.
        let file = unsafe { File::from_raw_fd(fd) };
        let metadata = file.metadata()?;
        if !metadata.file_type().is_fifo()
            || metadata.nlink() != links
            || file_identity(&file).map_err(native_io)? != expected
        {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        Ok(file)
    }
    /// Creates the FIFO itself, so no existing-file observation can mint this
    /// event. The retained reader keeps its inode alive until its pin is made.
    pub(crate) fn create_containment_fifo(&self) -> std::io::Result<CreatedContainmentFifo> {
        use std::os::fd::{AsRawFd, FromRawFd};
        let name = checked_fifo_name(b"writers.fifo")?;
        // SAFETY: actual parent FD and validated NUL-terminated fixed basename.
        if unsafe { libc::mkfifoat(self.directory.as_raw_fd(), name.as_ptr().cast(), 0o600) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: retained actual parent FD and validated basename; nonblocking.
        let fd = unsafe {
            libc::openat(
                self.directory.as_raw_fd(),
                name.as_ptr().cast(),
                libc::O_RDONLY | libc::O_NONBLOCK | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            )
        };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: successful openat returned this uniquely owned descriptor.
        let file = unsafe { File::from_raw_fd(fd) };
        let id = file_identity(&file).map_err(native_io)?;
        self.open_pinned_fifo(b"writers.fifo", id, 1)?;
        Ok(CreatedContainmentFifo { file })
    }
    pub(crate) fn pin_created_containment_fifo(
        &self,
        created: &CreatedContainmentFifo,
        registry: &Self,
        pin_name: &[u8],
    ) -> std::io::Result<CreatedFifoPin> {
        use std::os::fd::AsRawFd;
        if pin_name == b"writers.fifo" {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        let pin = checked_fifo_name(pin_name)?;
        let source = checked_fifo_name(b"writers.fifo")?;
        let id = file_identity(created.file()).map_err(native_io)?;
        self.open_pinned_fifo(b"writers.fifo", id, 1)?;
        // SAFETY: retained source/registry FDs, validated one-component names;
        // zero flags link only the existing entry and never replace a pin.
        if unsafe {
            libc::linkat(
                self.directory.as_raw_fd(),
                source.as_ptr().cast(),
                registry.directory.as_raw_fd(),
                pin.as_ptr().cast(),
                0,
            )
        } != 0
        {
            return Err(std::io::Error::last_os_error());
        }
        self.open_pinned_fifo(b"writers.fifo", id, 2)?;
        let file = registry.open_pinned_fifo(pin_name, id, 2)?;
        self.sync_namespace()?;
        registry.sync_namespace()?;
        Ok(CreatedFifoPin { file })
    }
    /// Caller must retain actual terminal kernel/root-closed authority. This
    /// performs only an exact special-class unlink; it confers no authority.
    pub(crate) fn unlink_pinned_fifo(
        &self,
        name: &[u8],
        expected: FileIdentity,
        links: u64,
    ) -> std::io::Result<()> {
        use std::os::fd::AsRawFd;
        let native = checked_fifo_name(name)?;
        let _pin = self.open_pinned_fifo(name, expected, links)?;
        // SAFETY: actual retained parent FD and validated special FIFO basename.
        if unsafe { libc::unlinkat(self.directory.as_raw_fd(), native.as_ptr().cast(), 0) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
}
