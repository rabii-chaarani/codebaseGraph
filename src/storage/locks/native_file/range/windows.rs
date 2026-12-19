use std::{fs::File, io, os::windows::fs::FileExt};
use windows_sys::Win32::Foundation::ERROR_LOCK_VIOLATION;

pub(super) fn write_at(file: &File, bytes: &[u8], offset: u64) -> io::Result<usize> {
    file.seek_write(bytes, offset)
}

fn fill(file: &File, offset: u64, bytes: &mut [u8]) -> io::Result<bool> {
    let mut done = 0;
    while done < bytes.len() {
        let at = offset
            .checked_add(done as u64)
            .ok_or(io::ErrorKind::InvalidInput)?;
        let n = file.seek_read(&mut bytes[done..], at)?;
        if n == 0 {
            return Ok(false);
        }
        done += n;
    }
    Ok(true)
}

pub(super) fn read_exact_at(file: &File, offset: u64, bytes: &mut [u8]) -> io::Result<()> {
    fill(file, offset, bytes)?
        .then_some(())
        .ok_or_else(|| io::ErrorKind::UnexpectedEof.into())
}

pub(in crate::storage::locks) fn read_header(file: &File, bytes: &mut [u8]) -> io::Result<bool> {
    fill(file, 0, bytes)
}

pub(in crate::storage::locks) fn is_locked_read(error: &io::Error) -> bool {
    error.raw_os_error() == Some(ERROR_LOCK_VIOLATION as i32)
}
