use std::net::TcpListener;
/// # Safety
/// The array must be an owned launchd allocation containing count open descriptors, or null.
pub(super) unsafe fn take_listener(
    fds: *mut libc::c_int,
    count: usize,
) -> Result<Option<TcpListener>, String> {
    use std::os::fd::FromRawFd;
    if count != 1 || fds.is_null() {
        if !fds.is_null() {
            for index in 0..count {
                unsafe { libc::close(*fds.add(index)) };
            }
            unsafe { libc::free(fds.cast()) };
        }
        return Err(format!(
            "launchd returned {count} descriptors for the managed MCP socket; expected one"
        ));
    }
    let fd = unsafe { *fds };
    unsafe { libc::free(fds.cast()) };
    Ok(Some(unsafe { TcpListener::from_raw_fd(fd) }))
}
