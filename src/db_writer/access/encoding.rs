#[cfg(windows)]
use super::*;
// CP_UTF8 is 65001. This byte-policy helper is tested without changing the
// process-global ANSI/OEM FileAPI mode. The whole absolute path participates.
#[cfg(any(windows, test))]
pub(in crate::db_writer) fn windows_native_encoding_matches(
    spelling: &str,
    effective_code_page: u32,
) -> bool {
    spelling.is_ascii() || effective_code_page == 65001
}

#[cfg(windows)]
pub(in crate::db_writer) fn windows_effective_file_api_code_page() -> u32 {
    use windows_sys::Win32::{
        Globalization::{GetACP, GetOEMCP},
        Storage::FileSystem::AreFileApisANSI,
    };
    // lbug 0.19's LocalFileSystem calls CreateFileA, whose process FileAPI
    // ANSI/OEM mode determines narrow filename decoding. Console code pages
    // and Rust's wide filesystem calls do not establish this equivalence.
    unsafe {
        if AreFileApisANSI() != 0 {
            GetACP()
        } else {
            GetOEMCP()
        }
    }
}

#[cfg(windows)]
pub(super) fn ensure_windows_native_encoding(path: &Path) -> Result<(), NativeError> {
    let spelling = path
        .to_str()
        .ok_or_else(|| NativeError::InvalidInput("database_path_not_utf8".into()))?;
    if !windows_native_encoding_matches(spelling, windows_effective_file_api_code_page()) {
        return Err(NativeError::InvalidInput(
            "database_path_windows_native_encoding_unsupported".into(),
        ));
    }
    Ok(())
}
