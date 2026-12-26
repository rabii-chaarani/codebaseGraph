use crate::error::NativeError;
use std::{fs, path::Path};

pub(super) fn ensure_regular_file(path: &Path) -> Result<(), NativeError> {
    if metadata_without_symlinks(path, "file")?.is_file() {
        return Ok(());
    }
    Err(NativeError::InvalidInput(format!(
        "expected regular file {}",
        path.display()
    )))
}

pub(super) fn metadata_without_symlinks(
    path: &Path,
    kind: &str,
) -> Result<fs::Metadata, NativeError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(NativeError::InvalidInput(format!(
            "refusing to use symlinked {kind} {}",
            path.display()
        )));
    }
    Ok(metadata)
}
