use crate::storage::locks::file_identity;
use std::{fs::File, io};

pub(super) fn reopen_exact(file: &File) -> io::Result<File> {
    let reopened = reopen(file)?;
    if file_identity(file).map_err(|_| io::ErrorKind::InvalidData)?
        != file_identity(&reopened).map_err(|_| io::ErrorKind::InvalidData)?
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(reopened)
}

fn reopen(file: &File) -> io::Result<File> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle};
    use windows_sys::Win32::{
        Foundation::{GENERIC_READ, INVALID_HANDLE_VALUE},
        Storage::FileSystem::{ReOpenFile, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE},
    };
    // A duplicated handle shares its cursor. ReOpenFile creates a new
    // file object for this exact inode without resolving a pathname.
    let handle = unsafe {
        ReOpenFile(
            file.as_raw_handle(),
            GENERIC_READ,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            0,
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the successful reopen returned one uniquely owned handle.
    let reopened = unsafe { File::from_raw_handle(handle) };
    Ok(reopened)
}
