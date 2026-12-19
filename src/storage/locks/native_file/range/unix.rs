use std::{fs::File, io, os::unix::fs::FileExt};

pub(super) fn write_at(file: &File, bytes: &[u8], offset: u64) -> io::Result<usize> {
    file.write_at(bytes, offset)
}

pub(super) fn read_exact_at(file: &File, offset: u64, bytes: &mut [u8]) -> io::Result<()> {
    file.read_exact_at(bytes, offset)
}

pub(in crate::storage::locks) fn read_header(file: &File, bytes: &mut [u8]) -> io::Result<bool> {
    read_exact_at(file, 0, bytes)?;
    Ok(true)
}

pub(in crate::storage::locks) fn is_locked_read(_: &io::Error) -> bool {
    false
}
