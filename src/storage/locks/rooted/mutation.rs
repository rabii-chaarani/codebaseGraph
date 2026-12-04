use super::{checked_relative_name, native_io, RootedDirectory};
use crate::storage::locks::{file_identity, FileIdentity};

impl RootedDirectory {
    /// Low-level entry operation only. Caller retains actual namespace ownership
    /// and the exact source's creation/origin proof; this helper grants neither.
    pub(crate) fn rename_file_no_replace(
        &self,
        name: &[u8],
        destination: &Self,
        target: &[u8],
        expected: FileIdentity,
    ) -> std::io::Result<()> {
        self.rename_no_replace(name, destination, target, expected, false)
    }
    pub(crate) fn rename_directory_no_replace(
        &self,
        name: &[u8],
        destination: &Self,
        target: &[u8],
        expected: FileIdentity,
    ) -> std::io::Result<()> {
        self.rename_no_replace(name, destination, target, expected, true)
    }
    fn rename_no_replace(
        &self,
        name: &[u8],
        destination: &Self,
        target: &[u8],
        expected: FileIdentity,
        directory: bool,
    ) -> std::io::Result<()> {
        let source_name = checked_relative_name(name)?;
        let target_name = checked_relative_name(target)?;
        let source = self.relative_handle(name, false, directory, true, false)?;
        if file_identity(&source).map_err(native_io)? != expected {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        #[cfg(unix)]
        {
            use std::os::fd::AsRawFd;
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            // SAFETY: both retained directory FDs and fixed NUL basenames live
            // through the native atomic exclusive-destination rename.
            let result = unsafe {
                libc::renameatx_np(
                    self.directory.as_raw_fd(),
                    source_name.as_ptr().cast(),
                    destination.directory.as_raw_fd(),
                    target_name.as_ptr().cast(),
                    libc::RENAME_EXCL,
                )
            };
            #[cfg(target_os = "linux")]
            // SAFETY: same anchored arguments; RENAME_NOREPLACE never overwrites.
            let result = unsafe {
                libc::renameat2(
                    self.directory.as_raw_fd(),
                    source_name.as_ptr().cast(),
                    destination.directory.as_raw_fd(),
                    target_name.as_ptr().cast(),
                    libc::RENAME_NOREPLACE,
                )
            };
            #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "linux")))]
            return Err(std::io::ErrorKind::Unsupported.into());
            if result != 0 {
                return Err(std::io::Error::last_os_error());
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::{
                Wdk::Storage::FileSystem::{
                    FileRenameInformation, NtSetInformationFile, FILE_RENAME_INFORMATION,
                },
                Win32::{
                    Foundation::{RtlNtStatusToDosError, HANDLE},
                    System::IO::IO_STATUS_BLOCK,
                },
            };
            #[repr(C)]
            struct Rename {
                flags: u32,
                root: HANDLE,
                length: u32,
                name: [u16; 256],
            }
            const _: () = assert!(
                std::mem::offset_of!(Rename, name)
                    == std::mem::offset_of!(FILE_RENAME_INFORMATION, FileName)
            );
            let _ = (source_name, target_name);
            let mut rename = Rename {
                flags: 0,
                root: destination.directory.as_raw_handle(),
                length: (target.len() * 2) as u32,
                name: [0; 256],
            };
            for (out, byte) in rename.name.iter_mut().zip(target) {
                *out = u16::from(*byte);
            }
            let mut status: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
            let len = std::mem::offset_of!(Rename, name) + target.len() * 2;
            // SAFETY: actual source handle carries DELETE; target is relative
            // to the retained destination HANDLE. Zero flags means no replace.
            let result = unsafe {
                NtSetInformationFile(
                    source.as_raw_handle(),
                    &mut status,
                    (&rename as *const Rename).cast(),
                    len as u32,
                    FileRenameInformation,
                )
            };
            if result < 0 {
                return Err(std::io::Error::from_raw_os_error(unsafe {
                    RtlNtStatusToDosError(result)
                } as i32));
            }
        }
        #[cfg(not(any(unix, windows)))]
        return Err(std::io::ErrorKind::Unsupported.into());
        let moved = destination.relative_handle(target, false, directory, false, false)?;
        if file_identity(&moved).map_err(native_io)? != expected {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        Ok(())
    }

    pub(crate) fn unlink_file(&self, name: &[u8], expected: FileIdentity) -> std::io::Result<()> {
        self.remove_entry(name, expected, false)
    }
    /// Atomic empty-only removal. Unknown siblings always produce NotEmpty;
    /// no recursive walk, control recreation or forced-delete fallback exists.
    pub(crate) fn remove_empty_directory(
        &self,
        name: &[u8],
        expected: FileIdentity,
    ) -> std::io::Result<()> {
        self.remove_entry(name, expected, true)
    }
    fn remove_entry(
        &self,
        name: &[u8],
        expected: FileIdentity,
        directory: bool,
    ) -> std::io::Result<()> {
        let native = checked_relative_name(name)?;
        let file = self.relative_handle(name, false, directory, true, false)?;
        if file_identity(&file).map_err(native_io)? != expected {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        #[cfg(unix)]
        {
            use std::os::fd::AsRawFd;
            // SAFETY: retained actual parent FD + validated basename; the kernel
            // enforces emptiness for directory removal at this instant.
            let result = unsafe {
                libc::unlinkat(
                    self.directory.as_raw_fd(),
                    native.as_ptr().cast(),
                    if directory { libc::AT_REMOVEDIR } else { 0 },
                )
            };
            if result != 0 {
                return Err(std::io::Error::last_os_error());
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::{
                Wdk::Storage::FileSystem::{
                    FileDispositionInformationEx, NtSetInformationFile,
                    FILE_DISPOSITION_INFORMATION_EX,
                },
                Win32::{
                    Foundation::RtlNtStatusToDosError,
                    Storage::FileSystem::{
                        FILE_DISPOSITION_FLAG_DELETE, FILE_DISPOSITION_FLAG_POSIX_SEMANTICS,
                    },
                    System::IO::IO_STATUS_BLOCK,
                },
            };
            let _ = native;
            let disposition = FILE_DISPOSITION_INFORMATION_EX {
                Flags: FILE_DISPOSITION_FLAG_DELETE | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS,
            };
            let mut status: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
            // SAFETY: DELETE access was acquired on this exact native object;
            // POSIX disposition removes the name now, while retaining native
            // DELETE sharing and empty-directory checks, even with our own pin.
            let result = unsafe {
                NtSetInformationFile(
                    file.as_raw_handle(),
                    &mut status,
                    (&disposition as *const FILE_DISPOSITION_INFORMATION_EX).cast(),
                    std::mem::size_of::<FILE_DISPOSITION_INFORMATION_EX>() as u32,
                    FileDispositionInformationEx,
                )
            };
            if result < 0 {
                return Err(std::io::Error::from_raw_os_error(unsafe {
                    RtlNtStatusToDosError(result)
                } as i32));
            }
        }
        #[cfg(not(any(unix, windows)))]
        return Err(std::io::ErrorKind::Unsupported.into());
        drop(file);
        Ok(())
    }
}
