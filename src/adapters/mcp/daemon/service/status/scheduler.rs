use super::*;
pub(in crate::adapters::mcp::daemon) fn inspect_task_scheduler(
    spec: &McpDaemonSpec,
    status: &mut PlatformServiceStatus,
) {
    let Some(schtasks) = executable_in_path("schtasks.exe") else {
        status.query_error =
            Some("platform service manager executable schtasks.exe is unavailable".to_string());
        return;
    };
    match run_output_bounded(
        &schtasks,
        &["/Query", "/TN", &spec.service_id, "/XML"],
        STOP_TIMEOUT,
    ) {
        Ok(output) if output.status.success() => {
            status.loaded = Some(true);
        }
        Ok(output) if service_not_loaded(&output) => {
            status.loaded = Some(false);
            status.state = "not_loaded".to_string();
        }
        Ok(output) => status.query_error = Some(command_failure(&schtasks, &output)),
        Err(error) => status.query_error = Some(error),
    }
}
