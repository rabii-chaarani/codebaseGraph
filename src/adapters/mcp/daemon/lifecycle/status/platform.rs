use super::*;
pub(super) fn inspect(
    service: &PlatformService,
    spec: &McpDaemonSpec,
    running: bool,
) -> PlatformServiceStatus {
    let mut service_status = service.inspect();
    if running && service_status.loaded != Some(false) {
        service_status.state = "running".to_string();
    } else if !running
        && service_status.loaded == Some(true)
        && service_status.state == "unknown"
        && read_daemon_failure(&spec.failure_path()).is_ok()
    {
        service_status.state = "failed".to_string();
    }
    service_status
}
