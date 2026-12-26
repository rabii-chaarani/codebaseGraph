use std::{fs::File, io, os::windows::io::AsRawHandle};
use windows_sys::{
    Wdk::Storage::FileSystem::{FileNamesInformation, NtQueryDirectoryFile},
    Win32::{
        Foundation::{RtlNtStatusToDosError, STATUS_NO_MORE_FILES},
        System::IO::IO_STATUS_BLOCK,
    },
};

pub(super) fn read_name_record(
    directory: &File,
    bytes: &mut [u8],
    first: bool,
) -> io::Result<bool> {
    let mut status: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
    // SAFETY: synchronous directory handle and fixed writable
    // FILE_NAMES_INFORMATION buffer; request one entry per call.
    let result = unsafe {
        NtQueryDirectoryFile(
            directory.as_raw_handle(),
            std::ptr::null_mut(),
            None,
            std::ptr::null(),
            &mut status,
            bytes.as_mut_ptr().cast(),
            bytes.len() as u32,
            FileNamesInformation,
            true,
            std::ptr::null(),
            first,
        )
    };
    read_outcome(result)
}

fn read_outcome(result: i32) -> io::Result<bool> {
    if result == STATUS_NO_MORE_FILES {
        return Ok(false);
    }
    if result < 0 {
        return Err(io::Error::from_raw_os_error(
            unsafe { RtlNtStatusToDosError(result) } as i32,
        ));
    }
    Ok(true)
}
