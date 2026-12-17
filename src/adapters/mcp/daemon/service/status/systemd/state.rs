pub(in crate::adapters::mcp::daemon) fn systemd_state(
    load_state: Option<&str>,
    active_state: Option<&str>,
    result: Option<&str>,
) -> &'static str {
    if load_state == Some("not-found") {
        "not_loaded"
    } else if active_state == Some("active") {
        "running"
    } else if active_state == Some("failed") || result.is_some_and(|value| value != "success") {
        "failed"
    } else if active_state == Some("inactive") {
        "stopped"
    } else {
        "unknown"
    }
}
