use super::*;
pub(super) fn bind_daemon_listener(spec: &McpDaemonSpec) -> Result<TcpListener, String> {
    #[cfg(target_os = "macos")]
    if let Some(listener) = activate_launchd_listener()? {
        return Ok(listener);
    }
    TcpListener::bind(("127.0.0.1", spec.port)).map_err(|error| error.to_string())
}

#[cfg(target_os = "macos")]
pub(super) fn activate_launchd_listener() -> Result<Option<TcpListener>, String> {
    use std::ffi::CString;

    let name = CString::new("mcp-http").expect("launchd socket name is static");
    let mut fds = std::ptr::null_mut();
    let mut count = 0_usize;
    let result = unsafe { launch_activate_socket(name.as_ptr(), &mut fds, &mut count) };
    if result == libc::ENOENT || result == libc::ESRCH {
        return Ok(None);
    }
    if result != 0 {
        return Err(format!(
            "launchd socket activation failed: {}",
            std::io::Error::from_raw_os_error(result)
        ));
    }
    // SAFETY: launchd returned success and transferred its descriptor array to us.
    unsafe { descriptors::take_listener(fds, count) }
}
#[cfg(target_os = "macos")]
extern "C" {
    fn launch_activate_socket(
        name: *const libc::c_char,
        fds: *mut *mut libc::c_int,
        count: *mut libc::size_t,
    ) -> libc::c_int;
}

#[cfg(target_os = "macos")]
mod descriptors;
