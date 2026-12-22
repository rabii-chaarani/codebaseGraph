use std::path::Path;
#[cfg(not(unix))]
pub(super) fn available(path: &Path) -> Option<u64> {
    fs2::available_space(path).ok()
}

#[cfg(unix)]
pub(super) fn available(path: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stats = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: the C string lives through statvfs and success initializes stats.
    let info = unsafe {
        if libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) != 0 {
            return None;
        }
        stats.assume_init()
    };
    let bytes = u128::from(info.f_bavail).checked_mul(u128::from(info.f_frsize))?;
    u64::try_from(bytes).ok()
}
