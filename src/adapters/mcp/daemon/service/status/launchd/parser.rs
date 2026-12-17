use super::*;
pub(in crate::adapters::mcp::daemon) fn parse_launchd_status(
    output: &str,
    status: &mut PlatformServiceStatus,
) {
    for line in output.lines().map(str::trim) {
        fields::parse_field(line, status);
    }
    status.state = match status.manager_state.as_deref() {
        Some("running") => "running",
        Some("not running")
            if status.last_exit_code.is_some_and(|code| code != 0) || status.result.is_some() =>
        {
            "failed"
        }
        Some("not running") => "stopped",
        Some(_) | None => "unknown",
    }
    .to_string();
}
