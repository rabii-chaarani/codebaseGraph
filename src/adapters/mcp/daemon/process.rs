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

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub(super) use unix::force_stop_process_group;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(super) use windows::force_stop_process_group;
