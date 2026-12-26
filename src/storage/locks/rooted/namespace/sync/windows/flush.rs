use std::{fs::File, io};

pub(super) fn flush_handle(writable: &File) -> io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::{
        Wdk::Storage::FileSystem::NtFlushBuffersFileEx,
        Win32::{Foundation::RtlNtStatusToDosError, System::IO::IO_STATUS_BLOCK},
    };
    let mut status: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
    // SAFETY: live actual directory handle and initialized output. A
    // denied/unsupported filesystem flush fails closed for attestation.
    let result = unsafe {
        NtFlushBuffersFileEx(
            writable.as_raw_handle(),
            0,
            std::ptr::null(),
            0,
            &mut status,
        )
    };
    if result < 0 {
        #[cfg(test)]
        eprintln!("namespace flush failed: {result:#x}");
        Err(std::io::Error::from_raw_os_error(
            unsafe { RtlNtStatusToDosError(result) } as i32,
        ))
    } else {
        Ok(())
    }
}
