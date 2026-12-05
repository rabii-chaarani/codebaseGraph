#[cfg(unix)]
mod fifo;
mod mutation;
mod traversal;

#[cfg(unix)]
pub(crate) use fifo::{CreatedContainmentFifo, CreatedFifoPin};

use super::fixed::{
    open_fixed_control, FixedControlError, FixedControlKind, FixedControlProblem,
    FixedControlScratch, FixedFileStamp,
};
use super::identity::{file_identity, file_link_count, FileIdentity};
use crate::error::NativeError;
use std::fs::{File, OpenOptions};
use std::path::Path;

/// Actual directory anchor for fixed-name creation. Relative native operations
/// address this retained object even if a public ancestor/name is substituted.
/// Opening/preparing the anchor belongs outside a cleanup execution permit.
pub(crate) struct RootedDirectory {
    directory: File,
    identity: FileIdentity,
    _same_thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
impl RootedDirectory {
    /// Nonlocking pin of the same actual directory incarnation. Native-use
    /// leases retain this handle without exporting namespace mutation authority.
    pub(crate) fn pin_handle(&self) -> std::io::Result<File> {
        self.directory.try_clone()
    }
    pub(crate) fn open(path: &Path, expected: FileIdentity) -> std::io::Result<Self> {
        Self::open_root(path, expected, true)
    }
    pub(crate) fn open_readonly_root(path: &Path, expected: FileIdentity) -> std::io::Result<Self> {
        Self::open_root(path, expected, false)
    }
    fn open_root(path: &Path, expected: FileIdentity, write: bool) -> std::io::Result<Self> {
        #[cfg(not(windows))]
        let _ = write;
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            use windows_sys::Win32::Storage::FileSystem::{
                FILE_ADD_FILE, FILE_ADD_SUBDIRECTORY, FILE_FLAG_BACKUP_SEMANTICS,
                FILE_FLAG_OPEN_REPARSE_POINT, FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES,
                FILE_WRITE_ATTRIBUTES, SYNCHRONIZE,
            };
            options
                .access_mode(
                    FILE_LIST_DIRECTORY
                        | FILE_READ_ATTRIBUTES
                        | SYNCHRONIZE
                        | if write {
                            FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY | FILE_WRITE_ATTRIBUTES
                        } else {
                            0
                        },
                )
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT);
        }
        let directory = options.open(path)?;
        let metadata = directory.metadata()?;
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes()
                & windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT
                != 0
            {
                return Err(std::io::ErrorKind::InvalidInput.into());
            }
        }
        let identity = file_identity(&directory).map_err(native_io)?;
        if identity != expected {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        Ok(Self {
            directory,
            identity,
            _same_thread: std::marker::PhantomData,
        })
    }
    pub(crate) fn identity(&self) -> FileIdentity {
        self.identity
    }
    pub(crate) fn create_new(&self, name: &[u8]) -> std::io::Result<File> {
        self.child(name, true)
    }
    pub(crate) fn open_existing(&self, name: &[u8]) -> std::io::Result<File> {
        self.child(name, false)
    }
    fn child(&self, name: &[u8], create: bool) -> std::io::Result<File> {
        self.relative_handle(name, create, false, false, true)
    }
    pub(crate) fn open_readonly_file(&self, name: &[u8]) -> std::io::Result<File> {
        self.relative_handle(name, false, false, false, false)
    }
    /// Query the named inode without requesting data access. Windows permits
    /// this while its exclusive creator still denies read/write/delete sharing.
    pub(crate) fn open_metadata_file(&self, name: &[u8]) -> std::io::Result<File> {
        self.relative_handle_access(name, false, false, false, false, true)
    }
    pub(crate) fn open_directory_readonly(&self, name: &[u8]) -> std::io::Result<Self> {
        let directory = self.relative_handle(name, false, true, false, false)?;
        let identity = file_identity(&directory).map_err(native_io)?;
        Ok(Self {
            directory,
            identity,
            _same_thread: std::marker::PhantomData,
        })
    }
    pub(crate) fn create_directory(&self, name: &[u8]) -> std::io::Result<Self> {
        self.child_directory(name, true)
    }
    pub(crate) fn open_directory(&self, name: &[u8]) -> std::io::Result<Self> {
        self.child_directory(name, false)
    }
    fn child_directory(&self, name: &[u8], create: bool) -> std::io::Result<Self> {
        let directory = self.relative_handle(name, create, true, false, true)?;
        let identity = file_identity(&directory).map_err(native_io)?;
        Ok(Self {
            directory,
            identity,
            _same_thread: std::marker::PhantomData,
        })
    }
    fn relative_handle(
        &self,
        name: &[u8],
        create: bool,
        directory: bool,
        delete: bool,
        write: bool,
    ) -> std::io::Result<File> {
        self.relative_handle_access(name, create, directory, delete, write, false)
    }
    fn relative_handle_access(
        &self,
        name: &[u8],
        create: bool,
        directory: bool,
        delete: bool,
        write: bool,
        metadata_only: bool,
    ) -> std::io::Result<File> {
        if name.is_empty()
            || name.len() >= 256
            || name == b"."
            || name == b".."
            || name
                .iter()
                .any(|byte| !byte.is_ascii() || matches!(*byte, b'/' | b'\\' | b':' | 0))
        {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        #[cfg(unix)]
        let file = {
            let _ = metadata_only;
            use std::os::fd::{AsRawFd, FromRawFd};
            let mut native = [0u8; 256];
            native[..name.len()].copy_from_slice(name);
            if create && directory {
                // SAFETY: retained actual parent FD and one validated basename.
                if unsafe {
                    libc::mkdirat(self.directory.as_raw_fd(), native.as_ptr().cast(), 0o700)
                } != 0
                {
                    return Err(std::io::Error::last_os_error());
                }
            }
            let _ = delete;
            let flags = if directory {
                libc::O_RDONLY | libc::O_DIRECTORY
            } else if write {
                libc::O_RDWR
            } else {
                libc::O_RDONLY
            } | libc::O_NOFOLLOW
                | libc::O_CLOEXEC
                | libc::O_NONBLOCK
                | if create && !directory {
                    libc::O_CREAT | libc::O_EXCL
                } else {
                    0
                };
            // SAFETY: actual directory FD is retained; native name is one
            // validated NUL-terminated basename with no separators/traversal.
            let fd = unsafe {
                libc::openat(
                    self.directory.as_raw_fd(),
                    native.as_ptr().cast(),
                    flags,
                    0o600,
                )
            };
            if fd < 0 {
                return Err(std::io::Error::last_os_error());
            }
            // SAFETY: successful openat returned a uniquely owned descriptor.
            unsafe { File::from_raw_fd(fd) }
        };
        #[cfg(windows)]
        let file = {
            use std::os::windows::io::{AsRawHandle, FromRawHandle};
            use windows_sys::{
                Wdk::{
                    Foundation::OBJECT_ATTRIBUTES,
                    Storage::FileSystem::{
                        NtCreateFile, FILE_CREATE, FILE_DIRECTORY_FILE, FILE_NON_DIRECTORY_FILE,
                        FILE_OPEN, FILE_OPEN_REPARSE_POINT, FILE_SYNCHRONOUS_IO_NONALERT,
                        FILE_WRITE_THROUGH,
                    },
                },
                Win32::{
                    Foundation::{
                        RtlNtStatusToDosError, GENERIC_READ, GENERIC_WRITE, OBJ_CASE_INSENSITIVE,
                        UNICODE_STRING,
                    },
                    Storage::FileSystem::{
                        DELETE, FILE_ADD_FILE, FILE_ADD_SUBDIRECTORY, FILE_ATTRIBUTE_NORMAL,
                        FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_READ_EA, FILE_SHARE_DELETE,
                        FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_WRITE_ATTRIBUTES, FILE_WRITE_EA,
                        SYNCHRONIZE,
                    },
                    System::IO::IO_STATUS_BLOCK,
                },
            };
            let mut native = [0u16; 256];
            for (out, byte) in native.iter_mut().zip(name) {
                *out = u16::from(*byte);
            }
            let mut unicode = UNICODE_STRING {
                Length: (name.len() * 2) as u16,
                MaximumLength: (name.len() * 2) as u16,
                Buffer: native.as_mut_ptr(),
            };
            let attributes = OBJECT_ATTRIBUTES {
                Length: std::mem::size_of::<OBJECT_ATTRIBUTES>() as u32,
                RootDirectory: self.directory.as_raw_handle(),
                ObjectName: &mut unicode,
                Attributes: OBJ_CASE_INSENSITIVE,
                SecurityDescriptor: std::ptr::null_mut(),
                SecurityQualityOfService: std::ptr::null_mut(),
            };
            let mut status: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
            let mut handle = std::ptr::null_mut();
            // SAFETY: all pointers refer to fixed initialized stack records;
            // RootDirectory is the live actual anchor, not a joined pathname.
            let result = unsafe {
                NtCreateFile(
                    &mut handle,
                    (if directory {
                        FILE_LIST_DIRECTORY
                            | FILE_READ_ATTRIBUTES
                            | FILE_READ_EA
                            | if write {
                                FILE_ADD_FILE
                                    | FILE_ADD_SUBDIRECTORY
                                    | FILE_WRITE_ATTRIBUTES
                                    | FILE_WRITE_EA
                            } else {
                                0
                            }
                    } else if metadata_only {
                        FILE_READ_ATTRIBUTES
                    } else {
                        GENERIC_READ | if write { GENERIC_WRITE } else { 0 }
                    }) | SYNCHRONIZE
                        | if delete { DELETE } else { 0 },
                    &attributes,
                    &mut status,
                    std::ptr::null(),
                    FILE_ATTRIBUTE_NORMAL,
                    FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                    if create { FILE_CREATE } else { FILE_OPEN },
                    (if directory {
                        FILE_DIRECTORY_FILE
                    } else {
                        FILE_NON_DIRECTORY_FILE
                    }) | FILE_OPEN_REPARSE_POINT
                        | FILE_SYNCHRONOUS_IO_NONALERT
                        | FILE_WRITE_THROUGH,
                    std::ptr::null(),
                    0,
                )
            };
            if result < 0 {
                return Err(std::io::Error::from_raw_os_error(unsafe {
                    RtlNtStatusToDosError(result)
                } as i32));
            }
            // SAFETY: successful NtCreateFile returned one owned file handle.
            unsafe { File::from_raw_handle(handle) }
        };
        #[cfg(not(any(unix, windows)))]
        return Err(std::io::ErrorKind::Unsupported.into());
        let metadata = file.metadata()?;
        if (directory && !metadata.is_dir())
            || (!directory
                && (!metadata.is_file() || file_link_count(&file).map_err(native_io)? != 1))
        {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if file.metadata()?.file_attributes()
                & windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT
                != 0
            {
                return Err(std::io::ErrorKind::InvalidInput.into());
            }
        }
        Ok(file)
    }
    #[cfg(windows)]
    fn reopen_pinned_directory(&self, access: u32) -> std::io::Result<File> {
        use std::os::windows::io::{AsRawHandle, FromRawHandle};
        use windows_sys::Win32::{
            Foundation::INVALID_HANDLE_VALUE,
            Storage::FileSystem::{
                FileIdType, OpenFileById, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
                FILE_ID_DESCRIPTOR, FILE_ID_DESCRIPTOR_0, FILE_SHARE_DELETE, FILE_SHARE_READ,
                FILE_SHARE_WRITE,
            },
        };
        let id = FILE_ID_DESCRIPTOR {
            dwSize: std::mem::size_of::<FILE_ID_DESCRIPTOR>() as u32,
            Type: FileIdType,
            Anonymous: FILE_ID_DESCRIPTOR_0 {
                FileId: self.identity.fixed_words().1 as i64,
            },
        };
        // SAFETY: the live pin prevents ID reuse; its own volume supplies
        // the hint. The descriptor is fixed-size and fully initialized.
        let handle = unsafe {
            OpenFileById(
                self.directory.as_raw_handle(),
                &id,
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                std::ptr::null(),
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            let error = std::io::Error::last_os_error();
            #[cfg(test)]
            eprintln!("namespace reopen failed: {error:?}");
            return Err(error);
        }
        // SAFETY: successful OpenFileById returned one owned handle.
        let reopened = unsafe { File::from_raw_handle(handle) };
        if file_identity(&reopened).map_err(native_io)? != self.identity {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        Ok(reopened)
    }
    pub(crate) fn sync_namespace(&self) -> std::io::Result<()> {
        #[cfg(not(windows))]
        {
            self.directory.sync_all()
        }
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::{
                Wdk::Storage::FileSystem::NtFlushBuffersFileEx,
                Win32::{
                    Foundation::{RtlNtStatusToDosError, GENERIC_WRITE},
                    Storage::FileSystem::FILE_READ_ATTRIBUTES,
                    System::IO::IO_STATUS_BLOCK,
                },
            };
            // Flush requires write access even when the directory was pinned
            // for observation. Reopen the exact object, never its pathname.
            let writable = self.reopen_pinned_directory(GENERIC_WRITE | FILE_READ_ATTRIBUTES)?;
            let mut status: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
            // SAFETY: live actual directory handle and initialized output. A
            // denied/unsupported filesystem flush fails closed for attestation.
            let result = unsafe {
                NtFlushBuffersFileEx(
                    writable.as_raw_handle(),
                    0,
                    std::ptr::null(),
                    0,
                    &mut status,
                )
            };
            if result < 0 {
                #[cfg(test)]
                eprintln!("namespace flush failed: {result:#x}");
                Err(std::io::Error::from_raw_os_error(
                    unsafe { RtlNtStatusToDosError(result) } as i32,
                ))
            } else {
                Ok(())
            }
        }
    }
}
fn native_io(error: NativeError) -> std::io::Error {
    match error {
        NativeError::Io(error) => error,
        _ => std::io::ErrorKind::InvalidInput.into(),
    }
}

fn checked_relative_name(name: &[u8]) -> std::io::Result<[u8; 256]> {
    if name.is_empty()
        || name.len() >= 256
        || name == b"."
        || name == b".."
        || name
            .iter()
            .any(|byte| !byte.is_ascii() || matches!(*byte, b'/' | b'\\' | b':' | 0))
    {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let mut native = [0; 256];
    native[..name.len()].copy_from_slice(name);
    Ok(native)
}

impl RootedDirectory {
    pub(crate) fn open_fixed(
        path: &Path,
        expected: FileIdentity,
        write: bool,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, FixedControlError> {
        let directory = open_fixed_control(path, FixedControlKind::Directory, write, scratch)?;
        let identity = FixedFileStamp::capture(&directory, FixedControlKind::Directory)?.identity();
        if identity != expected {
            return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
        }
        Ok(Self {
            directory,
            identity,
            _same_thread: std::marker::PhantomData,
        })
    }
}

impl RootedDirectory {
    pub(crate) fn metadata(&self) -> std::io::Result<std::fs::Metadata> {
        self.directory.metadata()
    }
}
