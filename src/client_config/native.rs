use super::{profile::is_absolute_directory_path, PathBuf};
use std::{ffi::OsString, os::windows::ffi::OsStringExt, ptr};
use windows_sys::Win32::UI::Shell::GetUserProfileDirectoryW;
mod token;
use token::TokenHandle;

pub(super) fn native_user_profile_dir() -> Result<PathBuf, String> {
    let token = token::open()?;
    let required_chars = size(&token)?;
    let mut buffer = vec![0_u16; required_chars as usize];
    let mut buffer_chars = required_chars;
    // SAFETY: token is live and buffer is writable for buffer_chars UTF-16 units; the length
    // pointer is writable for the API's result.
    let succeeded =
        unsafe { GetUserProfileDirectoryW(token.0, buffer.as_mut_ptr(), &mut buffer_chars) };
    if succeeded == 0 {
        return Err(format!(
            "GetUserProfileDirectoryW failed: {}",
            std::io::Error::last_os_error()
        ));
    }

    decode(&buffer)
}

fn decode(buffer: &[u16]) -> Result<PathBuf, String> {
    let nul = buffer
        .iter()
        .position(|unit| *unit == 0)
        .ok_or_else(|| "GetUserProfileDirectoryW returned an unterminated path".to_string())?;
    let path = PathBuf::from(OsString::from_wide(&buffer[..nul]));
    if is_absolute_directory_path(&path) {
        Ok(path)
    } else {
        Err(format!(
            "GetUserProfileDirectoryW returned an invalid absolute profile directory: {}",
            path.display()
        ))
    }
}

fn size(token: &TokenHandle) -> Result<u32, String> {
    let mut required_chars = 0_u32;
    // SAFETY: token is live; the API accepts a null output buffer for its sizing call, and the
    // required_chars pointer is writable.
    let first_call =
        unsafe { GetUserProfileDirectoryW(token.0, ptr::null_mut(), &mut required_chars) };
    if required_chars == 0 {
        let detail = if first_call == 0 {
            std::io::Error::last_os_error().to_string()
        } else {
            "the API returned an empty profile path".to_string()
        };
        return Err(format!(
            "GetUserProfileDirectoryW sizing call failed: {detail}"
        ));
    }

    Ok(required_chars)
}
