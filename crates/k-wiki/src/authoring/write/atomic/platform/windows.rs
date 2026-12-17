use std::{io, path::Path};
use std::{iter, os::windows::ffi::OsStrExt};

const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
const MOVEFILE_WRITE_THROUGH: u32 = 0x8;

#[link(name = "kernel32")]
extern "system" {
    fn MoveFileExW(existing_file_name: *const u16, new_file_name: *const u16, flags: u32) -> i32;
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(iter::once(0))
        .collect()
}
pub(in crate::authoring::write::atomic) fn replace_file(
    temporary: &Path,
    destination: &Path,
) -> io::Result<()> {
    let temporary = wide(temporary);
    let destination = wide(destination);
    // SAFETY: both paths are encoded as owned, NUL-terminated UTF-16 buffers
    // that remain alive for the duration of the synchronous Win32 call.
    let replaced = unsafe {
        MoveFileExW(
            temporary.as_ptr(),
            destination.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if replaced == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
