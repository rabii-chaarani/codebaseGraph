use super::{absolute_path, ClientExecutable, Path, PathBuf};

pub(super) fn discover_non_windows(
    program: &str,
    path_entries: &[PathBuf],
    current_dir: &Path,
) -> Result<Option<ClientExecutable>, String> {
    let requested = Path::new(program);
    if requested.is_absolute() || requested.components().count() > 1 {
        let path = absolute_path(requested, current_dir)?;
        return Ok(path.is_file().then_some(ClientExecutable { path }));
    }

    for directory in path_entries {
        let candidate = absolute_path(&directory.join(requested), current_dir)?;
        if candidate.is_file() && is_executable(&candidate) {
            return Ok(Some(ClientExecutable { path: candidate }));
        }
    }
    Ok(None)
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let Ok(path) = CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };

    // SAFETY: CString provides a valid, NUL-terminated native path for access.
    unsafe { libc::access(path.as_ptr(), libc::X_OK) == 0 }
}

#[cfg(all(not(unix), not(windows)))]
fn is_executable(_path: &Path) -> bool {
    true
}
