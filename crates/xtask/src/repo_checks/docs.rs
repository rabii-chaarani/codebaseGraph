use std::path::{Component, Path};
mod resolve;
use resolve::{canonical_root, relative_path};
mod containment;
mod inspect;
pub(super) fn eligible(path: &Path) -> bool {
    path.starts_with("docs")
        && path.extension() == Some(std::ffi::OsStr::new("py"))
        && path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}
pub(crate) fn is_docs_helper_path(root: &Path, candidate: &Path) -> Result<bool, String> {
    let Some(relative) = relative_path(root, candidate)? else {
        return Ok(false);
    };
    if !eligible(relative) {
        return Ok(false);
    }
    let repository_root = canonical_root(root)?;
    inspect::check(&repository_root, relative)
}
