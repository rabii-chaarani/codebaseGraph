use std::path::{Path, PathBuf};
pub(super) fn canonical_root(root: &Path) -> Result<PathBuf, String> {
    root.canonicalize().map_err(|error| {
        format!(
            "cannot resolve repository root {} for the docs Python exception: {error}",
            root.display()
        )
    })
}
pub(super) fn relative_path<'a>(
    root: &Path,
    candidate: &'a Path,
) -> Result<Option<&'a Path>, String> {
    if let Ok(relative) = candidate.strip_prefix(root) {
        return Ok(Some(relative));
    }
    if !candidate.is_absolute() {
        return Ok(Some(candidate));
    }
    Ok(candidate.strip_prefix(canonical_root(root)?).ok())
}
