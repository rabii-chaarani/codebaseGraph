use super::*;
pub(super) fn canonicalize_existing_directory(
    path: &Path,
    display: &str,
) -> Result<PathBuf, AuthoringError> {
    let canonical = path
        .canonicalize()
        .map_err(|error| AuthoringError::io("resolve directory", display, error))?;
    let metadata = fs::metadata(&canonical)
        .map_err(|error| AuthoringError::io("inspect directory", display, error))?;
    if !metadata.is_dir() {
        return Err(AuthoringError::invalid_request(format!(
            "`{display}` is not a directory"
        )));
    }
    Ok(canonical)
}

pub(super) fn configured_path(
    repository: &ResolvedRepositoryRoot,
    bundle: &BundleRoot,
) -> Result<PathBuf, AuthoringError> {
    let root_path = if bundle.root_path.is_absolute() {
        canonicalize_existing_directory(
            &bundle.root_path,
            bundle.root_path.to_string_lossy().as_ref(),
        )?
    } else {
        let display = normalize_directory_path(&bundle.root_path.to_string_lossy())?;
        let resolved_path = resolve_path_within_root(&repository.root_path, &display, false)?;
        canonicalize_existing_directory(&resolved_path, &display)?
    };
    Ok(root_path)
}
