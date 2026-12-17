use super::*;
pub(super) fn provision(spec: &McpDaemonSpec) -> Result<fs::File, String> {
    fs::create_dir_all(&spec.state_dir).map_err(|error| {
        format!(
            "failed to create daemon state directory {}: {error}",
            spec.state_dir.display()
        )
    })?;
    acquire_bounded_lock(
        &spec.state_dir.join(DAEMON_SERVICE_LOCK_FILE),
        START_TIMEOUT,
    )
}
pub(super) fn install(
    spec: &McpDaemonSpec,
    service: &PlatformService,
    attempt_started_at: u64,
) -> Result<(), String> {
    if let Err(error) = service.install_and_start() {
        record_service_failure_if_newer(spec, attempt_started_at, "service_install", &error);
        return Err(rollback::rollback(service, error));
    }
    Ok(())
}
