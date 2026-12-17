use super::*;
pub(super) fn next_backup_path(repo_root: &Path, state_dir: &Path) -> Result<PathBuf, String> {
    let parent = repo_root.parent().ok_or_else(|| {
        format!(
            "repository root {} must have a parent directory for reinstall backup",
            repo_root.display()
        )
    })?;
    let repo_name = repo_root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("repository");
    for index in 0..1000 {
        let suffix = if index == 0 {
            "reinstall-backup".to_string()
        } else {
            format!("reinstall-backup-{index}")
        };
        let candidate = parent.join(format!("{repo_name}.codebaseGraph.{suffix}"));
        validate_reinstall_backup_path(repo_root, &candidate)?;
        if !candidate.exists() {
            return Ok(candidate);
        }
    }
    Err(format!(
        "failed to choose reinstall backup path outside repository {} for {}",
        repo_root.display(),
        state_dir.display()
    ))
}
