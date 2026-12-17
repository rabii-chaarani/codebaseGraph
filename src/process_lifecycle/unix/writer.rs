use super::*;
pub(super) fn verify(fd: i32, device: u64, inode: u64) -> Result<(), String> {
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if flags < 0 || flags & libc::O_ACCMODE != libc::O_WRONLY {
        return Err("inherited containment fd is not a writer".into());
    }
    let metadata = File::from(
        unsafe { BorrowedFd::borrow_raw(fd) }
            .try_clone_to_owned()
            .map_err(err)?,
    )
    .metadata()
    .map_err(err)?;
    if !metadata.file_type().is_fifo() || metadata.dev() != device || metadata.ino() != inode {
        return Err("inherited containment writer identity mismatch".into());
    }
    Ok(())
}
