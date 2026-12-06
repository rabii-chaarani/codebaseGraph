use std::fs;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{path_identity, FileIdentity};

use super::reject_file_alias;

pub(in crate::storage::maintenance::lifecycle::ownership) fn optional_resource_identity(
    path: &Path,
) -> Result<Option<FileIdentity>, NativeError> {
    match fs::symlink_metadata(path) {
        Ok(_) => {
            reject_file_alias(path)?;
            path_identity(path).map(Some)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}
