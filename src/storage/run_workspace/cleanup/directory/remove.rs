use super::walk::{missing_ok, observed_without_symlinks, visit_children};
use crate::error::NativeError;
use std::{fs, path::Path};

pub(super) fn remove_validated_path(path: &Path) -> Result<(), NativeError> {
    // Recheck each entry at the effect boundary, after the first full walk.
    let Some(metadata) = observed_without_symlinks(path)? else {
        return Ok(());
    };
    if metadata.is_dir() {
        if visit_children(path, remove_validated_path)? {
            missing_ok(fs::remove_dir(path))?;
        }
    } else {
        missing_ok(fs::remove_file(path))?;
    }
    Ok(())
}
