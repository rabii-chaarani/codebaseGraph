use std::path::{Path, PathBuf};

pub(super) fn absolute_path(path: &Path, current_dir: &Path) -> Result<PathBuf, String> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    if !current_dir.is_absolute() {
        return Err("current directory is not absolute; cannot pin client executable".to_string());
    }
    let absolute = current_dir.join(path);
    if !absolute.is_absolute() {
        return Err(format!(
            "client executable path cannot be pinned to an absolute path: {}",
            path.display()
        ));
    }
    Ok(absolute)
}
