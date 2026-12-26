use super::walk::{missing_ok, observed_without_symlinks};
use crate::error::NativeError;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn confined_root(root: &Path, runs_root: &Path) -> Result<Option<PathBuf>, NativeError> {
    if observed_without_symlinks(root)?.is_none() {
        return Ok(None);
    }
    let canonical_runs_root = fs::canonicalize(runs_root)?;
    let Some(canonical_root) = missing_ok(fs::canonicalize(root))? else {
        return Ok(None);
    };
    if canonical_root.parent() != Some(canonical_runs_root.as_path()) {
        return Err(NativeError::InvalidInput(format!(
            "refusing to remove run path outside root: {}",
            root.display()
        )));
    }
    Ok(Some(canonical_root))
}
