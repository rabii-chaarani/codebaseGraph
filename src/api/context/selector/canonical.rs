use super::*;
pub(super) fn canonical_repository_path(path: &Path) -> Result<PathBuf, String> {
    let path = path
        .canonicalize()
        .map_err(|error| format!("failed to resolve repo root {}: {error}", path.display()))?;
    if !path.is_dir() {
        return Err(format!(
            "resolved repository root is not a directory: {}",
            path.display()
        ));
    }
    Ok(path)
}
pub(super) fn canonical_config_path(path: &Path) -> Result<PathBuf, String> {
    path.canonicalize().map_err(|error| {
        format!(
            "failed to resolve install config {}: {error}",
            path.display()
        )
    })
}

pub(super) fn canonical_config_repository_path(
    path: &Path,
    config_path: Option<&Path>,
) -> Result<PathBuf, String> {
    let resolved = if path.is_absolute() {
        path.to_path_buf()
    } else if let Some(config_path) = config_path {
        config_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(path)
    } else {
        std::env::current_dir()
            .map_err(|error| format!("failed to read current directory: {error}"))?
            .join(path)
    };
    canonical_repository_path(&resolved)
}
