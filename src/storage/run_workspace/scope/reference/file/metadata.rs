use crate::error::NativeError;
use std::{fs, path::Path};

pub(super) fn valid_scope_entry(path: &Path) -> Result<bool, NativeError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.into()),
    };
    Ok(metadata.is_file() && !metadata.file_type().is_symlink() && metadata.len() <= 16384)
}
