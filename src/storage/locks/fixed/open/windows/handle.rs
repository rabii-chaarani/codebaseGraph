use super::{path::EncodedPath, File, FixedControlError};
use std::os::windows::io::FromRawHandle;
use windows_sys::Win32::{Foundation::INVALID_HANDLE_VALUE, Storage::FileSystem as winfs};

pub(super) fn open_existing(path: EncodedPath<'_>, access: u32) -> Result<File, FixedControlError> {
    // SAFETY: the fixed aligned UTF-16 array is NUL-terminated and lives
    // through the call. OPEN_EXISTING creates nothing; the returned unique
    // handle is adopted below only after checking INVALID_HANDLE_VALUE.
    let handle = unsafe {
        winfs::CreateFileW(
            path.as_ptr(),
            access,
            winfs::FILE_SHARE_READ | winfs::FILE_SHARE_WRITE | winfs::FILE_SHARE_DELETE,
            std::ptr::null(),
            winfs::OPEN_EXISTING,
            winfs::FILE_FLAG_BACKUP_SEMANTICS | winfs::FILE_FLAG_OPEN_REPARSE_POINT,
            std::ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(std::io::Error::last_os_error().into());
    }
    // SAFETY: this is the successful uniquely owned CreateFileW result.
    let file = unsafe { File::from_raw_handle(handle) };
    Ok(file)
}
