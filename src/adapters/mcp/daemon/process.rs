#[cfg(unix)]
use std::thread;
#[cfg(unix)]
use std::time::{Duration, Instant};

#[cfg(unix)]
pub(super) fn become_process_group_owner() -> Result<(), String> {
    let result = unsafe { libc::setpgid(0, 0) };
    if result == 0 || unsafe { libc::getpgrp() == libc::getpid() } {
        Ok(())
    } else {
        Err(format!(
            "failed to establish managed MCP daemon process group: {}",
            std::io::Error::last_os_error()
        ))
    }
}

#[cfg(not(unix))]
pub(super) fn become_process_group_owner() -> Result<(), String> {
    Ok(())
}

#[cfg(unix)]
pub(super) fn force_stop_process_group(pid: u32) -> Result<(), String> {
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

#[cfg(windows)]
pub(super) fn force_stop_process_group(pid: u32) -> Result<(), String> {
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

#[cfg(unix)]
pub(super) fn pid_is_alive(pid: u32) -> bool {
    let result = unsafe { libc::kill(pid as i32, 0) };
    result == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

#[cfg(windows)]
pub(super) fn pid_is_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        false
    } else {
        unsafe { CloseHandle(handle) };
        true
    }
}
