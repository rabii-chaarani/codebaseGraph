use super::*;
pub(super) fn validate(repo_root: &Path, candidate: &Path) -> Result<(), String> {
    let repo_parent = repo_root.parent().ok_or_else(|| {
        format!(
            "repository root {} must have a parent directory for reinstall backup",
            repo_root.display()
        )
    })?;
    let candidate_parent = candidate.parent().ok_or_else(|| {
        format!(
            "reinstall backup path must have a parent directory: {}",
            candidate.display()
        )
    })?;
    if canonical_or_self(candidate_parent) != repo_parent {
        return Err(format!(
            "reinstall backup path must be a sibling of repository root {}: {}",
            repo_root.display(),
            candidate.display()
        ));
    }
    Ok(())
}
