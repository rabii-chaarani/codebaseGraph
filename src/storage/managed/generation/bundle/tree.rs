use super::paths::metadata_without_symlinks;
use crate::error::NativeError;
use std::{fs, path::Path};

pub(in crate::storage::managed) fn ensure_directory_without_symlinks(
    path: &Path,
) -> Result<(), NativeError> {
    if metadata_without_symlinks(path, "path")?.is_dir() {
        for entry in fs::read_dir(path)? {
            validate_child(&entry?.path())?;
        }
    }
    Ok(())
}

fn validate_child(path: &Path) -> Result<(), NativeError> {
    if metadata_without_symlinks(path, "path")?.is_dir() {
        return ensure_directory_without_symlinks(path);
    }
    Ok(())
}
