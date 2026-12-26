mod confinement;
mod remove;
#[cfg(test)]
mod tests;
mod walk;

use crate::error::NativeError;
use std::path::Path;

pub(in crate::storage::run_workspace) fn remove_run_tree(root: &Path) -> Result<(), NativeError> {
    let parent = root.parent().ok_or_else(|| {
        NativeError::InvalidInput(format!("run path {} has no parent", root.display()))
    })?;
    remove_run_root_confined(root, parent)
}

pub(in crate::storage) fn remove_run_root_confined(
    root: &Path,
    runs_root: &Path,
) -> Result<(), NativeError> {
    let Some(path) = confinement::confined_root(root, runs_root)? else {
        return Ok(());
    };
    walk::validate_tree_has_no_symlinks(&path)?;
    remove::remove_validated_path(&path)
}
