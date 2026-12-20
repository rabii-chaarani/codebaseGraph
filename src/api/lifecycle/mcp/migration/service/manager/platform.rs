use super::*;
#[cfg_attr(target_os = "linux", path = "platform/linux.rs")]
#[cfg_attr(target_os = "macos", path = "platform/macos.rs")]
#[cfg_attr(windows, path = "platform/windows.rs")]
mod native;
#[cfg(windows)]
pub(in crate::api::lifecycle::mcp::migration::service) use native::path;

pub(in crate::api::lifecycle::mcp::migration::service) fn unregister(
    id: &str,
    path: &Path,
) -> Result<(), String> {
    native::unregister(id, path)
}
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(in crate::api::lifecycle::mcp::migration::service) fn path(
    _: &Path,
    id: &str,
) -> Result<PathBuf, String> {
    #[cfg(target_os = "linux")]
    let relative = format!(".config/systemd/user/{id}.service");
    #[cfg(target_os = "macos")]
    let relative = format!("Library/LaunchAgents/{id}.plist");
    Ok(home()?.join(relative))
}
