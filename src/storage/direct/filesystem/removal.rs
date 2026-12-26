use super::{durability::sync_parent, ensure_not_symlink};
use crate::error::NativeError;
use std::{fs, path::Path};

pub(in crate::storage::direct) fn remove_if_safe_if_present(
    path: &Path,
) -> Result<(), NativeError> {
    if path.exists() {
        remove_if_safe(path)?;
    }
    Ok(())
}

pub(in crate::storage::direct) fn remove_if_safe(path: &Path) -> Result<(), NativeError> {
    ensure_not_symlink(path)?;
    fs::remove_file(path)?;
    sync_parent(path)
}
