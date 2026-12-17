use super::*;
pub(in crate::api::lifecycle) fn remove_exact_path(path: &Path) -> std::io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    remove::remove_exact_path_with_metadata(path, &metadata)
}

pub(in crate::api::lifecycle) fn remove_partial_state_tree(
    repo_root: &Path,
    state_dir: &Path,
) -> std::io::Result<()> {
    validate_state_dir_path(repo_root, state_dir)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    remove_exact_path(state_dir)
}

fn validate_state_dir_path(repo_root: &Path, state_dir: &Path) -> Result<(), String> {
    let expected = repo_root.join(".codebaseGraph");
    if canonical_or_self(state_dir) != canonical_or_self(&expected) {
        return Err(format!(
            "refusing to remove unexpected state directory {}; expected {}",
            state_dir.display(),
            expected.display()
        ));
    }
    Ok(())
}
