use super::*;
pub(super) fn remove_backup(repo_root: &Path, path: Option<&Path>) -> Result<(), String> {
    let Some(path) = path else {
        return Ok(());
    };
    validate_reinstall_backup_path(repo_root, path)?;
    remove_exact_path(path).map_err(|error| {
        format!(
            "failed to remove reinstall backup {} after successful setup: {error}",
            path.display()
        )
    })
}
