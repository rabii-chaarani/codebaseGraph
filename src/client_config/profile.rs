use super::{Path, PathBuf};

pub(super) fn resolve_windows_profile_directory<F>(
    user_profile: Option<PathBuf>,
    native_profile: F,
) -> Result<PathBuf, String>
where
    F: FnOnce() -> Result<PathBuf, String>,
{
    if let Some(path) = user_profile
        .as_ref()
        .filter(|path| is_absolute_directory_path(path))
    {
        return Ok(path.clone());
    }

    let native_path =
        native_profile().map_err(|error| lookup_error(user_profile.as_deref(), error))?;
    if is_absolute_directory_path(&native_path) {
        Ok(native_path)
    } else {
        Err(format!(
            "native Windows user profile is not a valid absolute directory: {}",
            native_path.display()
        ))
    }
}

pub(super) fn is_absolute_directory_path(path: &Path) -> bool {
    !path.as_os_str().is_empty() && path.is_absolute() && path.is_dir()
}

fn lookup_error(user_profile: Option<&Path>, error: String) -> String {
    if let Some(path) = user_profile {
        format!(
                "USERPROFILE is not a valid absolute Windows directory ({}), and native profile lookup failed: {error}",
                path.display()
            )
    } else {
        format!("native Windows user profile lookup failed: {error}")
    }
}
