use crate::error::NativeError;
use std::{fs, path::Path};

pub(in crate::storage::direct) fn ensure_regular_file(path: &Path) -> Result<(), NativeError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(NativeError::InvalidInput(format!(
            "refusing to publish symlinked file {}",
            path.display()
        )));
    }
    if metadata.is_file() {
        Ok(())
    } else {
        Err(NativeError::InvalidInput(format!(
            "direct publish candidate is not a file: {}",
            path.display()
        )))
    }
}

pub(in crate::storage::direct) fn ensure_not_symlink(path: &Path) -> Result<(), NativeError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(NativeError::InvalidInput(format!(
            "refusing to replace symlinked path {}",
            path.display()
        )));
    }
    Ok(())
}
