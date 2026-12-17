use super::*;
use process::{force_stop_process_group, pid_is_alive};
use std::{
    thread,
    time::{Duration, Instant},
};
pub(super) fn stop_owned(pid: u32) -> Result<(), String> {
    wait(pid);
    if pid_is_alive(pid) {
        force_stop_process_group(pid)?;
    }
    wait(pid);
    if pid_is_alive(pid) {
        return Err(format!("managed MCP daemon PID {pid} did not stop"));
    }
    Ok(())
}
fn wait(pid: u32) {
    let deadline = Instant::now() + STOP_TIMEOUT;
    while Instant::now() < deadline && pid_is_alive(pid) {
        thread::sleep(Duration::from_millis(50));
    }
}
pub(super) fn request(previous: Option<&state::McpDaemonState>) -> bool {
    let Some(state) = previous.filter(|s| probe::probe_health(s).is_ok()) else {
        return false;
    };
    let _ = probe::request_shutdown(state);
    true
}
