use super::{File, NativeIoBytes, NAME};
use std::os::windows::io::AsRawHandle;
use windows_sys::{Wdk::Storage::FileSystem::NtQueryEaFile, Win32::System::IO::IO_STATUS_BLOCK};

pub(super) fn query(file: &File, bytes: &mut NativeIoBytes<128>) -> (i32, usize) {
    let bytes = &mut bytes.0;
    let mut aligned_query = NativeIoBytes([0u8; 32]);
    let query = &mut aligned_query.0;
    query[4] = NAME.len() as u8;
    query[5..5 + NAME.len()].copy_from_slice(NAME);
    let mut io: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
    let status = unsafe {
        NtQueryEaFile(
            file.as_raw_handle(),
            &mut io,
            bytes.as_mut_ptr().cast(),
            bytes.len() as u32,
            true,
            query.as_ptr().cast(),
            (6 + NAME.len()) as u32,
            std::ptr::null(),
            true,
        )
    };
    (status, io.Information)
}
