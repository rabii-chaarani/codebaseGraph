use super::*;
#[cfg(target_os = "linux")]
pub(in crate::api::lifecycle::mcp::migration::service) fn path(
    _: &Path,
    id: &str,
) -> Result<PathBuf, String> {
    Ok(home()?.join(format!(".config/systemd/user/{id}.service")))
}
#[cfg(target_os = "linux")]
pub(in crate::api::lifecycle::mcp::migration::service) fn unregister(
    id: &str,
    path: &Path,
) -> Result<(), String> {
    let unit = format!("{id}.service");
    let active = run(
        "/usr/bin/systemctl",
        &["--user", "show", "-p", "FragmentPath", "--value", &unit],
    )?;
    if Path::new(&active) != path {
        return Err("Unexpected systemd service definition".into());
    }
    run("/usr/bin/systemctl", &["--user", "disable", "--now", &unit]).map(drop)
}
#[cfg(target_os = "macos")]
pub(in crate::api::lifecycle::mcp::migration::service) fn path(
    _: &Path,
    id: &str,
) -> Result<PathBuf, String> {
    Ok(home()?.join(format!("Library/LaunchAgents/{id}.plist")))
}
#[cfg(target_os = "macos")]
pub(in crate::api::lifecycle::mcp::migration::service) fn unregister(
    id: &str,
    path: &Path,
) -> Result<(), String> {
    let uid = run("/usr/bin/id", &["-u"])?;
    let target = format!("gui/{uid}/{id}");
    let active = run("/bin/launchctl", &["print", &target])?;
    if !active.contains(&format!("path = {}\n", path.display())) {
        return Err("Unexpected launchd service definition".into());
    }
    run("/bin/launchctl", &["bootout", &target]).map(drop)
}
#[cfg(windows)]
pub(in crate::api::lifecycle::mcp::migration::service) fn path(
    root: &Path,
    _: &str,
) -> Result<PathBuf, String> {
    Ok(root.join("mcp-daemon-task.xml"))
}
#[cfg(windows)]
pub(in crate::api::lifecycle::mcp::migration::service) fn unregister(
    id: &str,
    path: &Path,
) -> Result<(), String> {
    let schtasks = r"C:\Windows\System32\schtasks.exe";
    let task = run(schtasks, &["/Query", "/TN", id, "/XML"])?.replace('\0', "");
    let manifest = config::read(path)?;
    for key in ["Command", "Arguments"] {
        let field = manifest
            .split_once(&format!("<{key}>"))
            .and_then(|(_, s)| s.split_once(&format!("</{key}>")))
            .ok_or("Missing task action")?
            .0;
        if !task.contains(&format!("<{key}>{field}</{key}>")) {
            return Err("Unexpected scheduled task definition".into());
        }
    }
    run(schtasks, &["/End", "/TN", id])?;
    run(schtasks, &["/Delete", "/TN", id, "/F"]).map(drop)
}
