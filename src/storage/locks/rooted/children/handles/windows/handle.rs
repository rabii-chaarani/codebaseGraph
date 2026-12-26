use super::{access, io, File, RelativeOpen, OBJECT_ATTRIBUTES};
use std::os::windows::io::FromRawHandle;
use windows_sys::{
    Wdk::Storage::FileSystem::NtCreateFile,
    Win32::{
        Foundation::RtlNtStatusToDosError, Storage::FileSystem as winfs,
        System::IO::IO_STATUS_BLOCK,
    },
};

pub(super) fn open(attributes: &OBJECT_ATTRIBUTES, options: RelativeOpen) -> io::Result<File> {
    let mut status: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
    let mut handle = std::ptr::null_mut();
    // SAFETY: initialized native records borrow the retained parent and basename.
    let result = unsafe {
        NtCreateFile(
            &mut handle,
            access::desired_access(options),
            attributes,
            &mut status,
            std::ptr::null(),
            winfs::FILE_ATTRIBUTE_NORMAL,
            winfs::FILE_SHARE_READ | winfs::FILE_SHARE_WRITE | winfs::FILE_SHARE_DELETE,
            access::disposition(options),
            access::create_options(options),
            std::ptr::null(),
            0,
        )
    };
    if result < 0 {
        return Err(std::io::Error::from_raw_os_error(
            unsafe { RtlNtStatusToDosError(result) } as i32,
        ));
    }
    // SAFETY: successful NtCreateFile returned one owned file handle.
    Ok(unsafe { File::from_raw_handle(handle) })
}
