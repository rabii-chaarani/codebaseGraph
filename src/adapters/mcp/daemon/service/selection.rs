use super::*;
impl PlatformService {
    pub(in crate::adapters::mcp::daemon) fn for_spec(spec: &McpDaemonSpec) -> Result<Self, String> {
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        {
            Ok(Self::select(spec))
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
        {
            let _ = spec;
            Err("managed MCP daemon services are unsupported on this platform".to_string())
        }
    }
    #[cfg(target_os = "macos")]
    fn select(spec: &McpDaemonSpec) -> Self {
        let path = home_dir()
            .join("Library/LaunchAgents")
            .join(format!("{}.plist", spec.service_id));
        Self::Launchd {
            spec: spec.clone(),
            path,
        }
    }
    #[cfg(target_os = "linux")]
    fn select(spec: &McpDaemonSpec) -> Self {
        let path = home_dir()
            .join(".config/systemd/user")
            .join(format!("{}.service", spec.service_id));
        Self::Systemd {
            spec: spec.clone(),
            path,
        }
    }
    #[cfg(windows)]
    fn select(spec: &McpDaemonSpec) -> Self {
        let path = spec.state_dir.join("mcp-daemon-task.xml");
        Self::TaskScheduler {
            spec: spec.clone(),
            path,
        }
    }
}
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
impl PlatformService {
    pub(in crate::adapters::mcp::daemon) fn manifest_path(&self) -> &std::path::Path {
        match self {
            Self::Launchd { path, .. }
            | Self::Systemd { path, .. }
            | Self::TaskScheduler { path, .. } => path,
        }
    }
}
