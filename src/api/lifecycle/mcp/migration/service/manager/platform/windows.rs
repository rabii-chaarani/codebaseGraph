use super::*;

pub(in crate::api::lifecycle::mcp::migration::service) fn path(
    root: &Path,
    _: &str,
) -> Result<PathBuf, String> {
    Ok(root.join("mcp-daemon-task.xml"))
}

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
