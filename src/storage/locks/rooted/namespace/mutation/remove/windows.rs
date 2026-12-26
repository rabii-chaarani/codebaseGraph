use std::os::windows::io::AsRawHandle;
use std::{fs::File, io};
use windows_sys::{
    Wdk::Storage::FileSystem::{
        FileDispositionInformationEx, NtSetInformationFile, FILE_DISPOSITION_INFORMATION_EX,
    },
    Win32::{
        Foundation::RtlNtStatusToDosError,
        Storage::FileSystem::{
            FILE_DISPOSITION_FLAG_DELETE, FILE_DISPOSITION_FLAG_POSIX_SEMANTICS,
        },
        System::IO::IO_STATUS_BLOCK,
    },
};

pub(super) fn unlink(file: &File) -> io::Result<()> {
    let disposition = FILE_DISPOSITION_INFORMATION_EX {
        Flags: FILE_DISPOSITION_FLAG_DELETE | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS,
    };
    let mut status: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
    // SAFETY: DELETE access was acquired on this exact native object;
    // POSIX disposition removes the name now, while retaining native
    // DELETE sharing and empty-directory checks, even with our own pin.
    let result = unsafe {
        NtSetInformationFile(
            file.as_raw_handle(),
            &mut status,
            (&disposition as *const FILE_DISPOSITION_INFORMATION_EX).cast(),
            std::mem::size_of::<FILE_DISPOSITION_INFORMATION_EX>() as u32,
            FileDispositionInformationEx,
        )
    };
    if result < 0 {
        return Err(std::io::Error::from_raw_os_error(
            unsafe { RtlNtStatusToDosError(result) } as i32,
        ));
    }
    Ok(())
}
