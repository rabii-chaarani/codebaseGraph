use super::{location, Tracked};
use crate::ci::{verify_index_entry, verify_worktree_blob, METADATA_PATHS};
use std::path::Path;

pub(super) fn verify(root: &Path, expected_sha: &str, tracked: &Tracked) -> Result<(), String> {
    for relative in METADATA_PATHS {
        let Some((mode, blob)) = tracked.get(relative) else {
            return Err(format!(
                "required release metadata is not tracked: {relative}"
            ));
        };
        if !matches!(mode.as_str(), "100644" | "100755") {
            return Err(format!(
                "required release metadata is not a regular tracked file: {relative}"
            ));
        }
        verify_index_entry(root, expected_sha, relative, mode, blob)?;
        verify_worktree_blob(root, relative, mode, blob)?;
        location::check(root, relative)?;
    }
    Ok(())
}
