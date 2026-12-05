mod decode;
mod query;

use super::{File, NativeIoBytes, NAME};
use windows_sys::Win32::Foundation::{
    RtlNtStatusToDosError, STATUS_EAS_NOT_SUPPORTED, STATUS_NONEXISTENT_EA_ENTRY,
    STATUS_NO_EAS_ON_FILE,
};

pub(in crate::storage::locks::native_file::nonce) fn created_file_nonce(
    file: &File,
) -> std::io::Result<Option<[u8; 32]>> {
    let mut bytes = NativeIoBytes([0u8; 128]);
    let (status, returned) = query::query(file, &mut bytes);
    if [
        STATUS_NO_EAS_ON_FILE,
        STATUS_NONEXISTENT_EA_ENTRY,
        STATUS_EAS_NOT_SUPPORTED,
    ]
    .contains(&status)
    {
        return Ok(None);
    }
    if status < 0 {
        return Err(std::io::Error::from_raw_os_error(
            unsafe { RtlNtStatusToDosError(status) } as i32,
        ));
    }
    Ok(decode::decode_nonce(&bytes.0, returned))
}
