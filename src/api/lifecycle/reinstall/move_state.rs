use super::*;
pub(in crate::api::lifecycle) fn reinstall_state(
    repo_root: &Path,
    paths: &GraphStatePaths,
    dry_run: bool,
) -> Result<ReinstallState, String> {
    if !paths.state_dir.exists() {
        return Ok(preview(&paths.state_dir, "unchanged", None));
    }
    let backup_path = next_backup_path(repo_root, &paths.state_dir)?;
    if dry_run {
        return Ok(preview(&paths.state_dir, "dry_run", Some(&backup_path)));
    }
    fs::rename(&paths.state_dir, &backup_path).map_err(|error| {
        format!(
            "failed to move existing graph state {} to {}: {error}",
            paths.state_dir.display(),
            backup_path.display()
        )
    })?;
    Ok(ReinstallState {
        payload: json!({
            "action": "backed_up",
            "path": paths.state_dir,
            "backup_path": backup_path,
        }),
        backup_path: Some(backup_path),
    })
}
pub(super) fn preview(path: &Path, action: &str, backup_path: Option<&Path>) -> ReinstallState {
    ReinstallState {
        payload: json!({"action":action,"path":path,"backup_path":backup_path}),
        backup_path: None,
    }
}
