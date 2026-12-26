use crate::error::NativeError;
use std::{fs, io, path::Path};

pub(in crate::storage::run_workspace::cleanup::directory) fn missing_ok<T>(
    value: io::Result<T>,
) -> Result<Option<T>, NativeError> {
    match value {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub(in crate::storage::run_workspace::cleanup::directory) fn observed_without_symlinks(
    path: &Path,
) -> Result<Option<fs::Metadata>, NativeError> {
    let Some(metadata) = missing_ok(fs::symlink_metadata(path))? else {
        return Ok(None);
    };
    if metadata.file_type().is_symlink() {
        return Err(NativeError::InvalidInput(format!(
            "refusing to remove symlinked path {}",
            path.display()
        )));
    }
    Ok(Some(metadata))
}
