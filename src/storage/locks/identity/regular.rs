use super::{file_identity, file_link_count, path_identity};
use crate::error::NativeError;
use std::fs::{self, File};
use std::path::Path;

pub(in crate::storage::locks) fn regular_unaliased(path: &Path) -> Result<bool, NativeError> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Ok(false);
    }
    let file = File::open(path)?;
    Ok(file_identity(&file)? == path_identity(path)? && file_link_count(&file)? == 1)
}
