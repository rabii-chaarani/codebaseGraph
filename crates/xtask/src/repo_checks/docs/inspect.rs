use std::{fs, path::Path};
pub(super) fn check(repository_root: &Path, relative: &Path) -> Result<bool, String> {
    let mut path = repository_root.to_path_buf();
    let mut components = relative.components().peekable();
    while let Some(component) = components.next() {
        path.push(component);
        let metadata = fs::symlink_metadata(&path).map_err(|error| {
            format!(
                "cannot inspect docs Python exception path {}: {error}; no exception is granted",
                path.display()
            )
        })?;
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "docs Python exception rejects symlink path {}; no exception is granted",
                path.display()
            ));
        }
        let is_last = components.peek().is_none();
        if (is_last && !metadata.is_file()) || (!is_last && !metadata.is_dir()) {
            return Ok(false);
        }
    }
    super::containment::check(repository_root, &path)
}
