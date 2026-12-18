use super::*;
pub(super) fn inspect(root: &Path, legacy: &identity::Legacy) -> Result<Option<PathBuf>, String> {
    let id = &legacy.id;
    let home = PathBuf::from(
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .ok_or("Missing home directory")?,
    );
    let path = if cfg!(target_os = "macos") {
        home.join(format!("Library/LaunchAgents/{id}.plist"))
    } else if cfg!(windows) {
        root.join(".codebaseGraph/mcp-daemon-task.xml")
    } else {
        home.join(format!(".config/systemd/user/{id}.service"))
    };
    if path.try_exists().map_err(error)? || root.join(".codebaseGraph/mcp-daemon.json").exists() {
        return Err("Stop and unregister the managed v4 service before migration".into());
    }
    Ok(None)
}
