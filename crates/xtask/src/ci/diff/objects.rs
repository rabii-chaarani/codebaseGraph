use super::super::{git, MAX_BLOB_SIZE};
use std::path::Path;

pub(super) fn verify_commit(repo: &Path, sha: &str) -> Result<(), ()> {
    let revision = format!("{sha}^{{commit}}");
    let output = git(
        repo,
        ["rev-parse", "--verify", "--end-of-options", &revision],
        256,
    )
    .map_err(|_| ())?;
    if !output.status.success() {
        return Err(());
    }
    let resolved = String::from_utf8(output.stdout).map_err(|_| ())?;
    if resolved.trim().eq_ignore_ascii_case(sha) {
        Ok(())
    } else {
        Err(())
    }
}

pub(super) fn read_blob(repo: &Path, commit: &str, path: &str) -> Result<Vec<u8>, ()> {
    let object = format!("{commit}:{path}");
    let output =
        git(repo, ["cat-file", "blob", &object], MAX_BLOB_SIZE as usize).map_err(|_| ())?;
    if !output.status.success() || output.stdout.len() as u64 > MAX_BLOB_SIZE {
        return Err(());
    }
    Ok(output.stdout)
}
