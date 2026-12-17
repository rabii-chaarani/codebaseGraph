mod path;
mod symlink;
use super::verify_worktree_blob;
use std::path::Path;

pub(super) fn verify_flagged_tracked_file(
    root: &Path,
    relative: &str,
    mode: &str,
    blob: &str,
) -> Result<(), String> {
    let path = path::validate(relative)?;
    let mut current = root.to_path_buf();
    let components: Vec<_> = path.components().collect();
    for (index, component) in components.iter().enumerate() {
        current.push(component.as_os_str());
        let metadata = std::fs::symlink_metadata(&current)
            .map_err(|_| format!("flagged tracked worktree path is unavailable: {relative}"))?;
        let leaf = index + 1 == components.len();
        if metadata.file_type().is_symlink() {
            symlink::validate_mode(leaf, mode, relative)?;
            return symlink::verify(root, &current, relative, blob);
        }
        path::check(root, &current, relative, &metadata, leaf)?;
    }
    if mode == "120000" {
        return Err(format!(
            "flagged tracked symlink is not a symlink: {relative}"
        ));
    }
    verify_worktree_blob(root, relative, mode, blob)
}
