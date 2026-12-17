use super::*;
pub(super) fn pipe() -> Result<(File, File), String> {
    let mut pipe = [-1; 2];
    if unsafe { libc::pipe(pipe.as_mut_ptr()) } != 0 {
        return Err(err(io::Error::last_os_error()));
    }
    let lifetime_reader = unsafe { File::from_raw_fd(pipe[0]) };
    let lifetime_writer = unsafe { File::from_raw_fd(pipe[1]) };
    for fd in pipe {
        if unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) } < 0 {
            return Err(err(io::Error::last_os_error()));
        }
    }
    Ok((lifetime_reader, lifetime_writer))
}
