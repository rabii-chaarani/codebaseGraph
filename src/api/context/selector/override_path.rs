use super::*;
pub(super) fn resolve_selector_path(path: &Path) -> Result<PathBuf, String> {
    // Direct-layout journal and lock names hash the destination spelling. Keep
    // that spelling stable for recovery; RepositoryIdentity canonicalizes the
    // same paths separately when it compares repository identity.
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    std::env::current_dir()
        .map(|current| current.join(path))
        .map_err(|error| format!("failed to read current directory: {error}"))
}

pub(super) fn safe_name(value: &str) -> String {
    let normalized: String = value
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = normalized.trim_matches(['.', '_', '-']);
    if trimmed.is_empty() {
        "repository".to_string()
    } else {
        trimmed.to_string()
    }
}
