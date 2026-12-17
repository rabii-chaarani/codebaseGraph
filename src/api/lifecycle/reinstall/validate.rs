use super::*;
pub(super) fn validate_reinstall_backup_path(
    repo_root: &Path,
    candidate: &Path,
) -> Result<(), String> {
    let repo_root = canonical_or_self(repo_root);
    sibling::validate(&repo_root, candidate)?;
    check_name(&repo_root, candidate)?;
    if let Ok(metadata) = fs::symlink_metadata(candidate) {
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "refusing to use symlinked reinstall backup path {}",
                candidate.display()
            ));
        }
    }
    if candidate.starts_with(&repo_root) {
        return Err(format!(
            "reinstall backup path must live outside repository root {}: {}",
            repo_root.display(),
            candidate.display()
        ));
    }
    Ok(())
}
fn check_name(repo_root: &Path, candidate: &Path) -> Result<(), String> {
    let repo_name = repo_root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("repository");
    if !names::valid_backup_name(
        candidate.file_name().and_then(|value| value.to_str()),
        repo_name,
    ) {
        return Err(format!(
            "reinstall backup path must use the managed backup filename for repository {}: {}",
            repo_root.display(),
            candidate.display()
        ));
    }
    Ok(())
}
