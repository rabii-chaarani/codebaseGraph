use super::*;
use probe::probe_health;
pub(super) fn read(spec: &McpDaemonSpec) -> (bool, Option<McpDaemonState>, Option<String>) {
    let state_present = spec.state_path().exists();
    let (state, read_error) = match read_daemon_state(&spec.state_path()) {
        Ok(state) => (Some(state), None),
        Err(_error) if !state_present => (None, None),
        Err(error) => (None, Some(error)),
    };
    (state_present, state, read_error)
}
pub(super) fn health(state: Option<&McpDaemonState>) -> (bool, Option<String>) {
    match state {
        Some(state) => match probe_health(state) {
            Ok(_) => (true, None),
            Err(error) => (false, Some(error)),
        },
        None => (false, None),
    }
}
