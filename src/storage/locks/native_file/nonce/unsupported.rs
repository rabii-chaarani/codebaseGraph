use std::{fs::File, io};

pub(super) fn created_file_nonce(_file: &File) -> io::Result<Option<[u8; 32]>> {
    Ok(None)
}

pub(super) fn create(_file: &File, _nonce: &[u8; 32]) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

pub(super) fn replace(file: &File, nonce: &[u8; 32]) -> io::Result<()> {
    create(file, nonce)
}
