mod mode;
use super::git;
use mode::worktree_executable;
use std::path::Path;

pub(super) fn verify_worktree_blob(
    root: &Path,
    relative: &str,
    expected_mode: &str,
    expected_blob: &str,
) -> Result<(), String> {
    let path_option = format!("--path={relative}");
    let actual = git(root, ["hash-object", &path_option, "--", relative], 256)
        .map_err(|_| format!("could not hash tracked worktree file: {relative}"))?;
    if !actual.status.success() || String::from_utf8_lossy(&actual.stdout).trim() != expected_blob {
        return Err(format!(
            "source checkout has tracked changes in worktree: {relative}"
        ));
    }
    if let Some(actual_executable) = worktree_executable(root, relative)? {
        if expected_mode == "100755" && !actual_executable
            || expected_mode == "100644" && actual_executable
        {
            return Err(format!(
                "source checkout has tracked mode changes in worktree: {relative}"
            ));
        }
    }
    Ok(())
}
