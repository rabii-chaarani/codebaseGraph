use crate::ci::git;
use std::path::Path;

pub(super) fn worktree_executable(root: &Path, relative: &str) -> Result<Option<bool>, String> {
    let configured = git(root, ["config", "--bool", "--get", "core.filemode"], 32)
        .map_err(|_| format!("could not read Git filemode setting: {relative}"))?;
    match configured.status.code() {
        Some(1) => {}
        Some(0) if String::from_utf8_lossy(&configured.stdout).trim() == "false" => {
            return Ok(None)
        }
        Some(0) if String::from_utf8_lossy(&configured.stdout).trim() == "true" => {}
        _ => return Err(format!("Git filemode setting is invalid: {relative}")),
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let metadata = std::fs::symlink_metadata(root.join(relative))
            .map_err(|_| format!("could not inspect tracked mode: {relative}"))?;
        Ok(Some(metadata.mode() & 0o111 != 0))
    }
    #[cfg(not(unix))]
    {
        let _ = (root, relative);
        Ok(None)
    }
}
