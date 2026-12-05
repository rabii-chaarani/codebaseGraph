mod read;
mod write;

pub(super) use self::read::created_file_nonce;

use std::fs::File;

const NAME: &[u8] = b"CODEBASEGRAPH.ORIGIN";

#[repr(align(8))]
struct NativeIoBytes<const N: usize>([u8; N]);

pub(super) fn create(file: &File, nonce: &[u8; 32]) -> std::io::Result<()> {
    write::store(file, nonce)
}

pub(super) fn replace(file: &File, nonce: &[u8; 32]) -> std::io::Result<()> {
    super::set_created_file_nonce(file, nonce)
}
