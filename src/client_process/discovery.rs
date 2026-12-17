use super::{env, ClientExecutable, Path, PathBuf};

/// Find a client executable using the current process PATH.
///
/// Windows extensionless names are searched in PATH order, checking
/// `.exe`, `.cmd`, then `.bat` in each directory. Other explicit Windows
/// extensions are rejected instead of consulting PATHEXT.
pub(crate) fn discover(program: &str) -> Result<Option<ClientExecutable>, String> {
    let path_entries = env::var_os("PATH")
        .map(|path| env::split_paths(&path).collect::<Vec<_>>())
        .unwrap_or_default();
    let current_dir = env::current_dir()
        .map_err(|error| format!("could not resolve the current directory: {error}"))?;
    discover_in_path(program, &path_entries, &current_dir)
}

pub(super) fn discover_in_path(
    program: &str,
    path_entries: &[PathBuf],
    current_dir: &Path,
) -> Result<Option<ClientExecutable>, String> {
    if program.contains('\0') {
        return Err("client executable name cannot contain NUL".to_string());
    }
    if program.is_empty() {
        return Err("client executable name cannot be empty".to_string());
    }

    #[cfg(windows)]
    {
        super::windows::discover_windows(program, path_entries, current_dir)
    }
    #[cfg(not(windows))]
    {
        super::platform::discover_non_windows(program, path_entries, current_dir)
    }
}
