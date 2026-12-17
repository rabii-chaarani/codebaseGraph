use crate::ci::git;
use std::path::Path;

pub(super) fn staged(root: &Path, expected_sha: &str) -> Result<(), String> {
    let staged = git(root, ["diff", "--cached", "--quiet", expected_sha, "--"], 0)
        .map_err(|_| "could not verify source checkout index state".to_string())?;
    match staged.status.code() {
        Some(0) => {}
        Some(1) => {
            return Err(
                "source checkout has staged tracked changes relative to --source-sha".to_string(),
            )
        }
        _ => return Err("could not verify source checkout index state".to_string()),
    }

    Ok(())
}

pub(super) fn worktree(root: &Path, expected_sha: &str) -> Result<(), String> {
    let worktree = git(
        root,
        [
            "-c",
            "diff.autoRefreshIndex=false",
            "diff",
            "--quiet",
            expected_sha,
            "--",
        ],
        0,
    )
    .map_err(|_| "could not verify source checkout tracked state".to_string())?;
    match worktree.status.code() {
        Some(0) => {}
        Some(1) => {
            return Err("source checkout has tracked changes relative to --source-sha".to_string())
        }
        _ => return Err("could not verify source checkout tracked state".to_string()),
    }
    Ok(())
}
