mod decode;

use super::{File, FixedControlError, FixedControlProblem, FixedFileStamp};

pub(super) fn capture(file: &File) -> Result<FixedFileStamp, FixedControlError> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        FileBasicInfo, GetFileInformationByHandle, GetFileInformationByHandleEx, GetFileType,
        BY_HANDLE_FILE_INFORMATION, FILE_BASIC_INFO, FILE_TYPE_DISK,
    };
    let handle = file.as_raw_handle();
    // SAFETY: File owns a live handle. Both output structs are native
    // POD, correctly aligned/sized, and read only after successful APIs.
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    let mut basic: FILE_BASIC_INFO = unsafe { std::mem::zeroed() };
    if unsafe { GetFileType(handle) } != FILE_TYPE_DISK {
        return Err(FixedControlError::Invalid(FixedControlProblem::WrongKind));
    }
    if unsafe { GetFileInformationByHandle(handle, &mut info) } == 0
        || unsafe {
            GetFileInformationByHandleEx(
                handle,
                FileBasicInfo,
                (&mut basic as *mut FILE_BASIC_INFO).cast(),
                std::mem::size_of::<FILE_BASIC_INFO>() as u32,
            )
        } == 0
    {
        return Err(std::io::Error::last_os_error().into());
    }
    decode::decode_stamp(info, basic)
}
