use super::*;
pub(in crate::process_lifecycle) fn configure_inherited_command(
    command: &mut Command,
) -> Result<(), String> {
    if let Some((fd, _)) = inherited_proof()? {
        let watch_fd = group::variable(WATCH_ENV)?;
        unsafe {
            command.pre_exec(move || {
                if libc::fcntl(fd, libc::F_SETFD, 0) < 0
                    || libc::fcntl(watch_fd, libc::F_SETFD, 0) < 0
                {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
    Ok(())
}
