use std::{
    fs,
    path::{Component, Path, PathBuf},
};
pub(super) fn resolve(root: &Path, uri: &str) -> Option<PathBuf> {
    let request_path = uri.trim_start_matches('/');
    let relative = if request_path.is_empty() {
        PathBuf::from("index.html")
    } else {
        PathBuf::from(request_path)
    };
    if relative
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return None;
    }

    let mut target = root.join(&relative);
    if !request_path.is_empty() && (target.is_dir() || uri.ends_with('/')) {
        target.push("index.html");
    }
    let canonical_root = fs::canonicalize(root).ok()?;
    let target = fs::canonicalize(target).ok()?;
    target.starts_with(canonical_root).then_some(target)
}
