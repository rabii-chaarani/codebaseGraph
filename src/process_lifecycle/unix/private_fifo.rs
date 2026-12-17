use super::*;
pub(super) fn fallback(path: &Path) -> Result<File, String> {
    let cpath = CString::new(path.as_os_str().as_encoded_bytes()).map_err(err)?;
    if unsafe { libc::mkfifo(cpath.as_ptr(), 0o600) } != 0 {
        return Err(err(io::Error::last_os_error()));
    }
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(path)
        .map_err(err)
}
