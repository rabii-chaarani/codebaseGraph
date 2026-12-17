use super::*;
pub(super) fn action(
    spec: &McpDaemonSpec,
    running: bool,
    version_mismatch: Option<bool>,
    service_status: &PlatformServiceStatus,
) -> Option<serde_json::Value> {
    if !running
        || version_mismatch == Some(true)
        || !service_status.manifest_current
        || service_status.loaded == Some(false)
    {
        Some(json!({
            "code": "start_daemon",
            "command": [
                spec.executable.to_string_lossy(),
                "mcp",
                "daemon",
                "start",
                "--config",
                spec.config_path.to_string_lossy(),
                "--port",
                spec.port.to_string(),
            ],
        }))
    } else {
        None
    }
}
