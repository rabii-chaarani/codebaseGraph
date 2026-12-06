use std::path::Path;

/// Retention-only predicate for old producer destructors. Any partial, malformed
/// or inaccessible workspace marker protects residue; this mints NO ownership.
pub(crate) fn workspace_retention_required(path: &Path) -> bool {
    for (index, ancestor) in path.ancestors().enumerate() {
        if index == 64 {
            return true;
        }
        for name in [
            ".workspace.binding",
            ".workspace.domain.json",
            ".workspace-writers.lock",
        ] {
            match std::fs::symlink_metadata(ancestor.join(name)) {
                Ok(_) => return true,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return true,
            }
        }
    }
    false
}
