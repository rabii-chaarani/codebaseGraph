use super::Tracked;
use crate::ci::{git, verify_flagged_tracked_file, verify_index_entry, MAX_DIFF_OUTPUT};
use std::path::Path;
mod entry;

pub(super) fn verify(root: &Path, expected_sha: &str, tracked: &Tracked) -> Result<(), String> {
    let flagged_paths = git(root, ["ls-files", "-v", "-z"], MAX_DIFF_OUTPUT)
        .map_err(|_| "could not inspect source checkout index flags".to_string())?;
    if !flagged_paths.status.success() {
        return Err("could not inspect source checkout index flags".to_string());
    }
    for entry in flagged_paths
        .stdout
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
    {
        if let Some(relative) = entry::flagged(entry)? {
            let Some((mode, blob)) = tracked.get(relative) else {
                return Err(format!(
                    "flagged tracked path is absent from expected source tree: {relative}"
                ));
            };
            verify_index_entry(root, expected_sha, relative, mode, blob)?;
            verify_flagged_tracked_file(root, relative, mode, blob)?;
        }
    }
    Ok(())
}
