use super::*;
pub(super) fn restore_backup(
    repo_root: &Path,
    state_dir: &Path,
    backup_path: Option<&Path>,
) -> Result<(), String> {
    if state_dir.exists() {
        let phase = if backup_path.is_some() {
            "before restore"
        } else {
            "after setup failure"
        };
        remove_partial_state_tree(repo_root, state_dir).map_err(|error| {
            format!(
                "failed to remove partial graph state {} {phase}: {error}",
                state_dir.display()
            )
        })?;
    }
    let Some(backup_path) = backup_path else {
        return Ok(());
    };
    fs::rename(backup_path, state_dir).map_err(|error| {
        format!(
            "failed to restore graph state backup {} to {}: {error}",
            backup_path.display(),
            state_dir.display()
        )
    })
}
