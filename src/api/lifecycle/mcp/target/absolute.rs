use super::*;
pub(super) fn absolutize_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

pub(super) fn normalize_existing_or_absolute_path(path: &Path) -> PathBuf {
    if let Ok(canonical) = path.canonicalize() {
        return canonical;
    }
    let absolute = absolutize_path(path);
    let mut candidate = absolute.as_path();
    while let Some(parent) = candidate.parent() {
        if let Ok(canonical_parent) = parent.canonicalize() {
            if let Ok(suffix) = absolute.strip_prefix(parent) {
                return normalize_path_components(&canonical_parent.join(suffix));
            }
            break;
        }
        candidate = parent;
    }
    normalize_path_components(&absolute)
}
