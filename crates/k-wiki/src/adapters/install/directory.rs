use super::*;
pub(super) fn ensure(
    parent: &Path,
    child: &str,
    label: &str,
    container: &str,
) -> Result<PathBuf, String> {
    let path = parent.join(child);
    match std::fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            return Err(format!("the default {label} is not a regular directory"))
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => std::fs::create_dir(&path)
            .map_err(|_| format!("the default {label} could not be created"))?,
        Err(_) => return Err(format!("the default {label} could not be inspected")),
    }
    let canonical = path
        .canonicalize()
        .map_err(|_| format!("the default {label} could not be located"))?;
    if !canonical.starts_with(parent) {
        return Err(format!("the default {label} escapes the {container}"));
    }
    Ok(canonical)
}
