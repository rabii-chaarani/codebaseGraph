use super::pid_is_alive;
pub(in crate::adapters::mcp::daemon) fn force_stop_process_group(pid: u32) -> Result<(), String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
    let handle = unsafe { OpenProcess(PROCESS_TERMINATE, 0, pid) };
    if handle.is_null() {
        return if pid_is_alive(pid) {
            Err(format!(
                "failed to open managed MCP daemon PID {pid} for termination"
            ))
        } else {
            Ok(())
        };
    }
    let terminated = unsafe { TerminateProcess(handle, 1) };
    unsafe { CloseHandle(handle) };
    if terminated == 0 && pid_is_alive(pid) {
        Err(format!("failed to terminate managed MCP daemon PID {pid}"))
    } else {
        Ok(())
    }
}
