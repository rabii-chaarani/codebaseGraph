pub(super) fn refresh_readiness(
    state: &str,
    enabled: Option<bool>,
    task_alive: Option<bool>,
) -> &str {
    if enabled == Some(false) || matches!(state, "disabled" | "off") {
        return "disabled";
    }
    match state {
        "running" => match task_alive {
            Some(true) => "ready",
            Some(false) => "stopped",
            None => "unknown",
        },
        "starting" | "retrying" | "blocked" | "standby" | "stopped" => state,
        _ => "unknown",
    }
}
