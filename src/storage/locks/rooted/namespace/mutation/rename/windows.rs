mod record;

use super::{io, RootedDirectory};
use std::fs::File;
use std::os::windows::io::AsRawHandle;
use windows_sys::{
    Wdk::Storage::FileSystem::{FileRenameInformation, NtSetInformationFile},
    Win32::{Foundation::RtlNtStatusToDosError, System::IO::IO_STATUS_BLOCK},
};

pub(super) fn rename(
    source: &File,
    destination: &RootedDirectory,
    target: &[u8],
) -> io::Result<()> {
    let rename = record::Rename::new(destination, target);
    let mut status: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
    // SAFETY: actual source handle carries DELETE; target is relative
    // to the retained destination HANDLE. Zero flags means no replace.
    let result = unsafe {
        NtSetInformationFile(
            source.as_raw_handle(),
            &mut status,
            rename.as_ptr(),
            rename.bytes_used(),
            FileRenameInformation,
        )
    };
    if result < 0 {
        return Err(std::io::Error::from_raw_os_error(
            unsafe { RtlNtStatusToDosError(result) } as i32,
        ));
    }
    Ok(())
}
