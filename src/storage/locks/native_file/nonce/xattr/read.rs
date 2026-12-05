mod raw;

use super::{File, NAME};
use std::io;

pub(in crate::storage::locks::native_file::nonce) fn created_file_nonce(
    file: &File,
) -> io::Result<Option<[u8; 32]>> {
    let mut nonce = [0; 32];
    let count = raw::read(file, &mut nonce);
    if count >= 0 {
        return Ok((count == 32).then_some(nonce));
    }
    let error = io::Error::last_os_error();
    #[cfg(target_os = "macos")]
    const MISSING: i32 = libc::ENOATTR;
    #[cfg(target_os = "linux")]
    const MISSING: i32 = libc::ENODATA;
    if matches!(error.raw_os_error(), Some(MISSING | libc::ENOTSUP)) {
        return Ok(None);
    }
    Err(error)
}
