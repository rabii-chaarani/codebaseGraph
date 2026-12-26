use std::fs;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{path_identity, FileIdentity};

use super::super::invalid;

pub(in crate::storage::maintenance::lifecycle::ownership) fn directory_identity(
    path: &Path,
) -> Result<FileIdentity, NativeError> {
    if !fs::symlink_metadata(path)?.is_dir() {
        return Err(invalid("use_root_not_directory"));
    }
    path_identity(path)
}
