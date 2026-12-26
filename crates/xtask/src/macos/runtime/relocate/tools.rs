use crate::macos::run;
use std::{path::Path, process::Command};

pub(super) fn change_dependency(path: &Path, old: &str, new: &str) -> Result<(), String> {
    let mut command = Command::new("install_name_tool");
    command.args(["-change", old, new]).arg(path);
    run(
        &mut command,
        &format!("rewrite dependency in {}", path.display()),
    )
}

pub(super) fn set_dylib_id(path: &Path, id: &str) -> Result<(), String> {
    let mut command = Command::new("install_name_tool");
    command.args(["-id", id]).arg(path);
    run(
        &mut command,
        &format!("set dylib ID for {}", path.display()),
    )
}
