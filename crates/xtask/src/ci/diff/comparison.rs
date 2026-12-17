use super::{
    super::{git, MAX_DIFF_OUTPUT},
    FAILED,
};
use std::path::Path;

pub(super) fn verify_ancestor(
    repo: &Path,
    base_sha: &str,
    head_sha: &str,
) -> Result<(), &'static str> {
    let output = git(
        repo,
        ["merge-base", "--is-ancestor", base_sha, head_sha],
        4096,
    )
    .map_err(|_| FAILED)?;
    match output.status.code() {
        Some(0) => Ok(()),
        Some(1) => Err("base-not-ancestor"),
        _ => Err(FAILED),
    }
}

pub(super) fn read(repo: &Path, base_sha: &str, head_sha: &str) -> Result<Vec<u8>, &'static str> {
    let output = git(
        repo,
        [
            "diff-tree",
            "--raw",
            "--no-abbrev",
            "-r",
            "-z",
            "--no-renames",
            "--no-ext-diff",
            "--no-textconv",
            base_sha,
            head_sha,
            "--",
        ],
        MAX_DIFF_OUTPUT,
    )
    .map_err(|_| FAILED)?;
    if !output.status.success() {
        return Err(FAILED);
    }
    Ok(output.stdout)
}
