use super::*;

pub(in crate::api::lifecycle::mcp::migration::service) fn path(
    _: &Path,
    id: &str,
) -> Result<PathBuf, String> {
    Ok(home()?.join(format!(".config/systemd/user/{id}.service")))
}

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
