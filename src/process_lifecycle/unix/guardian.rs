use std::os::unix::{
    fs::PermissionsExt,
    process::{CommandExt, ExitStatusExt},
};
use std::{
    fs, io,
    path::Path,
    process::{Command, ExitStatus},
};

pub(in crate::process_lifecycle) fn configure_guardian(command: &mut Command) {
    // SAFETY: the child only calls async-signal-safe setsid and captures errno.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

pub(in crate::process_lifecycle) fn secure_workdir(path: &Path) -> io::Result<()> {
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
}

pub(in crate::process_lifecycle) fn exit_signal(status: &ExitStatus) -> Option<i32> {
    status.signal()
}
