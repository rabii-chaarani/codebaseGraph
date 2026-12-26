use std::path::Path;

pub(super) fn validate(relative: &str) -> Result<&Path, String> {
    let path = Path::new(relative);
    if path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        return Err("flagged tracked path is invalid".to_string());
    }
    Ok(path)
}

pub(super) fn check(
    root: &Path,
    current: &Path,
    relative: &str,
    metadata: &std::fs::Metadata,
    leaf: bool,
) -> Result<(), String> {
    if if leaf {
        !metadata.is_file()
    } else {
        !metadata.is_dir()
    } {
        return Err(format!(
            "flagged tracked path is not a regular worktree file: {relative}"
        ));
    }
    let canonical = std::fs::canonicalize(current)
        .map_err(|_| format!("flagged tracked worktree path is unavailable: {relative}"))?;
    if !canonical.starts_with(root) {
        return Err(format!(
            "flagged tracked path escapes source checkout: {relative}"
        ));
    }
    Ok(())
}
