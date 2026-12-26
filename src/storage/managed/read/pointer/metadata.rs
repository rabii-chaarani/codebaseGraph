use crate::error::NativeError;
use std::{fs, path::Path};

pub(in crate::storage::managed::read) fn existing_metadata(
    path: &Path,
) -> Result<Option<fs::Metadata>, NativeError> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
        Ok(metadata) => Ok(Some(metadata)),
    }
}

pub(super) fn regular_pointer_exists(path: &Path) -> Result<bool, NativeError> {
    let Some(metadata) = existing_metadata(path)? else {
        return Ok(false);
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(NativeError::InvalidInput(format!(
            "active generation pointer is not a regular file: {}",
            path.display()
        )));
    }
    Ok(true)
}
