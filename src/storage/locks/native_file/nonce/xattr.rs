mod read;
mod write;

pub(super) use self::read::created_file_nonce;

use std::{ffi::CStr, fs::File};

#[cfg(target_os = "macos")]
const NAME: &CStr = c"com.codebasegraph.origin";
#[cfg(target_os = "linux")]
const NAME: &CStr = c"user.codebasegraph.origin";

pub(super) fn create(file: &File, nonce: &[u8; 32]) -> std::io::Result<()> {
    write::store(file, nonce, libc::XATTR_CREATE)
}

pub(super) fn replace(file: &File, nonce: &[u8; 32]) -> std::io::Result<()> {
    write::store(file, nonce, libc::XATTR_REPLACE)
}
