use std::{fs::File, io};

pub(super) fn write_at(_: &File, _: &[u8], _: u64) -> io::Result<usize> {
    Err(io::ErrorKind::Unsupported.into())
}

pub(super) fn read_exact_at(_: &File, _: u64, _: &mut [u8]) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

pub(in crate::storage::locks) fn read_header(_: &File, _: &mut [u8]) -> io::Result<bool> {
    Ok(false)
}

pub(in crate::storage::locks) fn is_locked_read(_: &io::Error) -> bool {
    false
}
