use super::*;
pub(in crate::process_lifecycle) fn configure_inherited_command(
    command: &mut Command,
) -> Result<(), String> {
    if let Some((fd, _)) = inherited_proof()? {
        let watch_fd = group::variable(WATCH_ENV)?;
        unsafe {
            command.pre_exec(move || inherit_descriptors(fd, watch_fd));
        }
    }
    Ok(())
}

// Called after fork. Only use async-signal-safe operations here.
pub(super) fn inherit_descriptors(fd: i32, watch_fd: i32) -> io::Result<()> {
    unsafe {
        if libc::fcntl(fd, libc::F_SETFD, 0) < 0 || libc::fcntl(watch_fd, libc::F_SETFD, 0) < 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}
