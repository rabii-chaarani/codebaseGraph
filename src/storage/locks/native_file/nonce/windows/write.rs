use super::{File, NativeIoBytes, NAME};

pub(super) fn store(file: &File, nonce: &[u8; 32]) -> std::io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::{
        Wdk::Storage::FileSystem::NtSetEaFile,
        Win32::{Foundation::RtlNtStatusToDosError, System::IO::IO_STATUS_BLOCK},
    };
    let mut aligned = NativeIoBytes([0u8; 64]);
    let bytes = &mut aligned.0;
    bytes[5] = NAME.len() as u8;
    bytes[6..8].copy_from_slice(&32u16.to_le_bytes());
    bytes[8..8 + NAME.len()].copy_from_slice(NAME);
    bytes[9 + NAME.len()..41 + NAME.len()].copy_from_slice(nonce);
    let mut io: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
    let status = unsafe {
        NtSetEaFile(
            file.as_raw_handle(),
            &mut io,
            bytes.as_ptr().cast(),
            (41 + NAME.len()) as u32,
        )
    };
    if status < 0 {
        return Err(std::io::Error::from_raw_os_error(
            unsafe { RtlNtStatusToDosError(status) } as i32,
        ));
    }
    Ok(())
}
