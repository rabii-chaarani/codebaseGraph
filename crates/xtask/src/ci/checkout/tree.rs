use super::{listing, Tracked};
use crate::ci::{git, MAX_DIFF_OUTPUT, METADATA_PATHS};
use std::path::Path;

pub(super) fn load(root: &Path, expected_sha: &str) -> Result<Tracked, String> {
    let tree = git(
        root,
        ["ls-tree", "-r", "-z", "--full-tree", expected_sha, "--"],
        MAX_DIFF_OUTPUT,
    )
    .map_err(|_| "could not inspect tracked source tree".to_string())?;
    if !tree.status.success() {
        return Err("could not inspect tracked source tree".to_string());
    }
    let tracked = listing::parse_tree(&tree.stdout)?;
    for relative in METADATA_PATHS {
        if !tracked.contains_key(relative) {
            return Err(format!(
                "required release metadata is not tracked: {relative}"
            ));
        }
    }
    Ok(tracked)
}
