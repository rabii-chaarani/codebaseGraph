use crate::ci::{git, is_full_sha};
use std::path::{Path, PathBuf};

pub(super) fn resolve(root: &Path, expected_sha: &str) -> Result<PathBuf, String> {
    if !is_full_sha(expected_sha) {
        return Err("source SHA must be a full 40-character hexadecimal commit".to_string());
    }
    let root = std::fs::canonicalize(root)
        .map_err(|_| "could not resolve source checkout root".to_string())?;
    if !root.is_dir() {
        return Err("source checkout root is not a directory".to_string());
    }
    verify_head(&root, expected_sha)?;
    Ok(root)
}

fn verify_head(root: &Path, expected_sha: &str) -> Result<(), String> {
    let head = git(
        root,
        ["rev-parse", "--verify", "--end-of-options", "HEAD^{commit}"],
        256,
    )
    .map_err(|_| "could not read source checkout HEAD".to_string())?;
    if !head.status.success() {
        return Err("could not read source checkout HEAD".to_string());
    }
    let actual_sha = String::from_utf8(head.stdout)
        .map_err(|_| "source checkout HEAD is not valid UTF-8".to_string())?;
    if !actual_sha.trim().eq_ignore_ascii_case(expected_sha) {
        return Err("source checkout HEAD does not match --source-sha".to_string());
    }

    Ok(())
}
