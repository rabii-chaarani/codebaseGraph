use super::*;
pub(in crate::adapters::mcp::daemon) fn inspect_launchd(
    spec: &McpDaemonSpec,
    status: &mut PlatformServiceStatus,
) {
    let Some(launchctl) = executable_in_path("launchctl") else {
        status.query_error =
            Some("platform service manager executable launchctl is unavailable".to_string());
        return;
    };
    let target = format!("gui/{}/{}", effective_user_id(), spec.service_id);
    match run_output_bounded(&launchctl, &["print", &target], STOP_TIMEOUT) {
        Ok(output) if output.status.success() => {
            status.loaded = Some(true);
            parse_launchd_status(&String::from_utf8_lossy(&output.stdout), status);
        }
        Ok(output) if service_not_loaded(&output) => {
            status.loaded = Some(false);
            status.state = "not_loaded".to_string();
        }
        Ok(output) => status.query_error = Some(command_failure(&launchctl, &output)),
        Err(error) => status.query_error = Some(error),
    }
}

mod fields;
mod parser;
pub(in crate::adapters::mcp::daemon) use parser::parse_launchd_status;
