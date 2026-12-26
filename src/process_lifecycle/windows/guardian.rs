use std::{
    io,
    path::Path,
    process::{Command, ExitStatus},
};

pub(in crate::process_lifecycle) fn configure_guardian(_: &mut Command) {}

pub(in crate::process_lifecycle) fn secure_workdir(_: &Path) -> io::Result<()> {
    // Windows sets the private security descriptor at directory creation.
    Ok(())
}

pub(in crate::process_lifecycle) fn exit_signal(_: &ExitStatus) -> Option<i32> {
    None
}
