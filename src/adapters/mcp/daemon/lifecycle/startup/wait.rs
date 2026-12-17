use super::*;
pub(super) fn wait_for_daemon(spec: &McpDaemonSpec) -> Result<McpDaemonState, Option<String>> {
    let deadline = Instant::now() + START_TIMEOUT;
    let mut verification_error = None;
    while Instant::now() < deadline {
        if let Ok(state) = read_daemon_state(&spec.state_path()) {
            if probe_health(&state).is_ok() {
                match verify::verify(spec, &state) {
                    Ok(()) => return Ok(state),
                    Err(error) => verification_error = Some(error),
                }
            }
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err(verification_error)
}
