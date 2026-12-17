use super::{Path, PathBuf};

pub(super) fn absolute_target_path<F>(target_path: &Path, current_dir: F) -> Result<PathBuf, String>
where
    F: FnOnce() -> std::io::Result<PathBuf>,
{
    if target_path.is_absolute() {
        return Ok(target_path.to_path_buf());
    }

    let current_dir = current_dir().map_err(|error| {
        format!("failed to read the original current directory for Windows config target: {error}")
    })?;
    if !current_dir.is_absolute() {
        return Err(format!(
            "original current directory is not absolute: {}",
            current_dir.display()
        ));
    }
    Ok(current_dir.join(target_path))
}

pub(super) fn parent_directory(absolute_target: &Path) -> Result<&Path, String> {
    let parent = absolute_target.parent().ok_or_else(|| {
        format!(
            "selected Windows client config target has no parent directory: {}",
            absolute_target.display()
        )
    })?;
    if !parent.is_absolute() {
        return Err(format!(
            "selected Windows client config parent is not absolute: {}",
            parent.display()
        ));
    }

    Ok(parent)
}
