use super::*;

pub(super) fn unregister(id: &str, path: &Path) -> Result<(), String> {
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
