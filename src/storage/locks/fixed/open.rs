use super::{
    FixedControlError, FixedControlKind, FixedControlProblem, FixedControlScratch, FixedFileStamp,
};
use crate::storage::maintenance_budget::ReservedBytes;
use std::fs::File;
use std::path::Path;

/// Existing-only, no-follow leaf open. The absolute address remains borrowed;
/// no process CWD lookup, file/parent creation, repair or retirement occurs.
pub(crate) fn open_fixed_control(
    path: &Path,
    kind: FixedControlKind,
    write: bool,
    scratch: &mut FixedControlScratch,
) -> Result<File, FixedControlError> {
    if !path.is_absolute() {
        return Err(FixedControlError::Invalid(FixedControlProblem::InvalidPath));
    }
    #[cfg(unix)]
    {
        use std::os::fd::FromRawFd;
        let bytes = path.as_os_str().as_encoded_bytes();
        if bytes.contains(&0) {
            return Err(FixedControlError::Invalid(FixedControlProblem::InvalidPath));
        }
        if bytes.len() >= scratch.path.len() {
            return Err(FixedControlError::Invalid(FixedControlProblem::PathTooLong));
        }
        scratch.path[..bytes.len()].copy_from_slice(bytes);
        scratch.path[bytes.len()] = 0;
        let pointer = scratch.path.as_ptr().cast();
        // SAFETY: the caller-reserved array contains one NUL-terminated native
        // path and stays borrowed through these calls; stat is writable native
        // POD. No create flags/mode argument or symlink-following open is used.
        let mut before: libc::stat = unsafe { std::mem::zeroed() };
        if unsafe { libc::lstat(pointer, &mut before) } != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        let expected_type = match kind {
            FixedControlKind::File => libc::S_IFREG,
            FixedControlKind::Directory => libc::S_IFDIR,
        };
        if before.st_mode & libc::S_IFMT == libc::S_IFLNK {
            return Err(FixedControlError::Invalid(FixedControlProblem::Aliased));
        }
        if before.st_mode & libc::S_IFMT != expected_type {
            return Err(FixedControlError::Invalid(FixedControlProblem::WrongKind));
        }
        let flags = (if write && kind == FixedControlKind::File {
            libc::O_RDWR
        } else {
            libc::O_RDONLY
        }) | libc::O_CLOEXEC
            | libc::O_NOFOLLOW
            | libc::O_NONBLOCK;
        let fd = unsafe { libc::open(pointer, flags) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        // SAFETY: successful open returned a new uniquely owned descriptor;
        // File now closes it on every success/error/unwind path.
        let file = unsafe { File::from_raw_fd(fd) };
        let mut opened: libc::stat = unsafe { std::mem::zeroed() };
        if unsafe { libc::fstat(fd, &mut opened) } != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        let mut after: libc::stat = unsafe { std::mem::zeroed() };
        if unsafe { libc::lstat(pointer, &mut after) } != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        if kind == FixedControlKind::File && (opened.st_nlink != 1 || after.st_nlink != 1) {
            return Err(FixedControlError::Invalid(FixedControlProblem::Aliased));
        }
        if opened.st_dev != before.st_dev
            || opened.st_ino != before.st_ino
            || opened.st_dev != after.st_dev
            || opened.st_ino != after.st_ino
            || opened.st_mode & libc::S_IFMT != expected_type
            || after.st_mode & libc::S_IFMT != expected_type
        {
            return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
        }
        Ok(file)
    }
    #[cfg(windows)]
    {
        use std::os::windows::{ffi::OsStrExt, io::FromRawHandle};
        use windows_sys::Win32::{
            Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE},
            Storage::FileSystem::{
                CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
                FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
                OPEN_EXISTING,
            },
        };
        let mut len = 0;
        for unit in path.as_os_str().encode_wide() {
            if unit == 0 {
                return Err(FixedControlError::Invalid(FixedControlProblem::InvalidPath));
            }
            if len + 1 >= scratch.path.len() {
                return Err(FixedControlError::Invalid(FixedControlProblem::PathTooLong));
            }
            scratch.path[len] = unit;
            len += 1;
        }
        scratch.path[len] = 0;
        let access = if kind == FixedControlKind::Directory {
            use windows_sys::Win32::Storage::FileSystem::{
                FILE_ADD_FILE, FILE_ADD_SUBDIRECTORY, FILE_LIST_DIRECTORY, FILE_WRITE_ATTRIBUTES,
                SYNCHRONIZE,
            };
            FILE_READ_ATTRIBUTES
                | FILE_LIST_DIRECTORY
                | SYNCHRONIZE
                | if write {
                    FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY | FILE_WRITE_ATTRIBUTES
                } else {
                    0
                }
        } else {
            GENERIC_READ | if write { GENERIC_WRITE } else { 0 }
        };
        // SAFETY: the fixed aligned UTF-16 array is NUL-terminated and lives
        // through the call. OPEN_EXISTING creates nothing; the returned unique
        // handle is adopted below only after checking INVALID_HANDLE_VALUE.
        let handle = unsafe {
            CreateFileW(
                scratch.path.as_ptr(),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                std::ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
                std::ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(std::io::Error::last_os_error().into());
        }
        // SAFETY: this is the successful uniquely owned CreateFileW result.
        let file = unsafe { File::from_raw_handle(handle) };
        FixedFileStamp::capture(&file, kind)?;
        Ok(file)
    }
    #[cfg(not(any(unix, windows)))]
    Err(FixedControlError::Invalid(FixedControlProblem::WrongKind))
}

/// Read at most the caller-reserved capacity, including an EOF check, and
/// reject in-place metadata changes. Address recheck uses a fresh fixed open;
/// retaining an old FD alone is not evidence about its current public name.
pub(crate) fn read_fixed_control(
    file: &mut File,
    stamp: &FixedFileStamp,
    buffer: &mut ReservedBytes,
) -> Result<usize, FixedControlError> {
    use std::io::{Read, Seek, SeekFrom};
    stamp.recheck(file)?;
    let len = usize::try_from(stamp.len)
        .map_err(|_| FixedControlError::Invalid(FixedControlProblem::Oversized))?;
    if len > buffer.as_slice().len() {
        return Err(FixedControlError::Invalid(FixedControlProblem::Oversized));
    }
    file.seek(SeekFrom::Start(0))?;
    file.read_exact(&mut buffer.as_mut_slice()[..len])?;
    let mut extra = [0; 1];
    if file.read(&mut extra)? != 0 {
        return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
    }
    stamp.recheck(file)?;
    Ok(len)
}
