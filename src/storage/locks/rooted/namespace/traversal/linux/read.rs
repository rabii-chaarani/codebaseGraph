use std::{fs::File, io, os::fd::AsRawFd};

pub(super) fn rewind(directory: &File) -> io::Result<()> {
    // SAFETY: the retained descriptor pins the directory throughout the call.
    if unsafe { libc::lseek(directory.as_raw_fd(), 0, libc::SEEK_SET) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub(super) fn read_batch<'a>(directory: &File, bytes: &'a mut [u8; 4096]) -> io::Result<&'a [u8]> {
    // SAFETY: Linux getdents64 ABI and fixed writable buffer.
    let count = unsafe {
        libc::syscall(
            libc::SYS_getdents64,
            directory.as_raw_fd(),
            bytes.as_mut_ptr(),
            bytes.len(),
        )
    };
    if count < 0 {
        return Err(io::Error::last_os_error());
    }
    bytes
        .get(..count as usize)
        .ok_or_else(|| io::ErrorKind::InvalidData.into())
}
