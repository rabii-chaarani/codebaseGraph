use std::ptr;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::TOKEN_QUERY;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
pub(super) struct TokenHandle(pub(super) HANDLE);

impl Drop for TokenHandle {
    fn drop(&mut self) {
        // SAFETY: OpenProcessToken created this owned handle and Drop runs exactly once.
        unsafe {
            CloseHandle(self.0);
        }
    }
}

pub(super) fn open() -> Result<TokenHandle, String> {
    let mut raw_token: HANDLE = ptr::null_mut();
    // SAFETY: GetCurrentProcess returns a valid pseudo-handle, and raw_token is writable.
    let opened = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut raw_token) };
    if opened == 0 {
        return Err(format!(
            "OpenProcessToken(TOKEN_QUERY) failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(TokenHandle(raw_token))
}
