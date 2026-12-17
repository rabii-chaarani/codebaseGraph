use super::*;

pub(super) fn normalize(absolute: PathBuf) -> Result<PathBuf, NativeError> {
    // Ordinary Win32 paths normalize these components differently from
    // extended namespaces; do not rely on wide/narrow API equivalence.
    if absolute.components().any(|part| matches!(part,
                Component::Normal(name) if name.to_str().map_or(true, |name| name.ends_with('.') || name.ends_with(' '))))
            {
                return Err(NativeError::InvalidInput("database_path_component_normalization_unsupported".into()));
            }
    Ok(absolute.components().collect())
}
