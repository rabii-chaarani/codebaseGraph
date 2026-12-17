use super::*;
pub(super) fn check(
    root: &Path,
    current: &Path,
    relative_path: &str,
    reject: bool,
) -> Result<(), AuthoringError> {
    if reject {
        return Err(AuthoringError::path_outside_repository(relative_path));
    }
    let canonical = current
        .canonicalize()
        .map_err(|error| AuthoringError::io("resolve symlink", relative_path, error))?;
    if !canonical.starts_with(root) {
        return Err(AuthoringError::path_outside_repository(relative_path));
    }
    Ok(())
}
