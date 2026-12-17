use super::pid_is_alive;
use std::thread;
#[cfg(unix)]
use std::time::{Duration, Instant};
pub(in crate::adapters::mcp::daemon) fn force_stop_process_group(pid: u32) -> Result<(), String> {
    let pid = i32::try_from(pid).map_err(|_| "daemon PID is outside platform range".to_string())?;
    let _ = unsafe { libc::kill(-pid, libc::SIGTERM) };
    let deadline = Instant::now() + Duration::from_secs(1);
    while Instant::now() < deadline && pid_is_alive(pid as u32) {
        thread::sleep(Duration::from_millis(25));
    }
    if pid_is_alive(pid as u32) {
        let result = unsafe { libc::kill(-pid, libc::SIGKILL) };
        if result != 0 && pid_is_alive(pid as u32) {
            return Err(format!(
                "failed to kill managed MCP daemon process group {pid}: {}",
                std::io::Error::last_os_error()
            ));
        }
    }
    Ok(())
}
