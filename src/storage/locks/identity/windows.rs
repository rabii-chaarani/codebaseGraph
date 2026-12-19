#[path = "windows/path.rs"]
mod path;

pub(super) use self::path::path_identity;

use super::FileIdentity;
use crate::error::NativeError;
use std::fs::File;
use std::os::windows::io::AsRawHandle;
use windows_sys::Win32::Storage::FileSystem::{
    GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
};

pub(crate) fn file_identity(file: &File) -> Result<FileIdentity, NativeError> {
    let info = file_information(file)?;
    let index = (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow);
    Ok(FileIdentity::from_fixed_words(
        u64::from(info.dwVolumeSerialNumber),
        index,
    ))
}

pub(crate) fn file_link_count(file: &File) -> Result<u64, NativeError> {
    Ok(u64::from(file_information(file)?.nNumberOfLinks))
}

fn file_information(file: &File) -> Result<BY_HANDLE_FILE_INFORMATION, NativeError> {
    // SAFETY: the synchronous call borrows the live file handle and writes a
    // fixed-size structure allocated for that purpose.
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(info)
}
pub(super) const DIRECTORY_NOT_EMPTY: Option<i32> =
    Some(windows_sys::Win32::Foundation::ERROR_DIR_NOT_EMPTY as i32);
