use super::*;
pub(crate) fn resolve_identity_path(
    path: &Path,
    config_path: Option<&Path>,
) -> Result<PathBuf, String> {
    let path = config_path
        .map(|config_path| resolve_config_path(path, config_path))
        .unwrap_or_else(|| path.to_path_buf());
    let absolute = if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .map_err(|error| format!("failed to read current directory: {error}"))?
            .join(path)
    };
    let (existing, unresolved) = prefix::split(&absolute);
    let normalized = existing.canonicalize().map_err(|error| {
        format!(
            "failed to resolve repository identity path {}: {error}",
            existing.display()
        )
    })?;
    Ok(append(normalized, unresolved))
}
fn append(mut normalized: PathBuf, unresolved: Vec<Component<'_>>) -> PathBuf {
    for component in unresolved {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                let _ = normalized.pop();
            }
            Component::Normal(name) => normalized.push(name),
            Component::Prefix(_) | Component::RootDir => {}
        }
    }
    normalized
}
