mod raw;
#[cfg(test)]
mod tests;

use super::{File, NAME};
use std::{io, mem::MaybeUninit};

pub(in crate::storage::locks::native_file::nonce) fn created_file_nonce(
    file: &File,
) -> io::Result<Option<[u8; 32]>> {
    let mut nonce = MaybeUninit::<[u8; 32]>::uninit();
    let count = raw::read(file, &mut nonce);
    if count == 32 {
        // SAFETY: fgetxattr reports 32 bytes written into the supplied buffer.
        return Ok(Some(unsafe { nonce.assume_init() }));
    }
    if count >= 0 {
        return Ok(None);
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
