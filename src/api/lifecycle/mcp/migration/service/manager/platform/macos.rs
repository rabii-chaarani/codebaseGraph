use super::*;

pub(super) fn unregister(id: &str, path: &Path) -> Result<(), String> {
    let uid = run("/usr/bin/id", &["-u"])?;
    let target = format!("gui/{uid}/{id}");
    let active = run("/bin/launchctl", &["print", &target])?;
    if !active.contains(&format!("path = {}\n", path.display())) {
        return Err("Unexpected launchd service definition".into());
    }
    run("/bin/launchctl", &["bootout", &target]).map(drop)
}
