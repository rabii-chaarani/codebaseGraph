use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::FileIdentity;

use super::super::super::directory_identity;

pub(in crate::storage::maintenance::lifecycle::ownership::reference_domain) fn artifact_identity(
    path: &Path,
) -> Result<Option<FileIdentity>, NativeError> {
    match fs::symlink_metadata(path) {
        Ok(_) => directory_identity(path).map(Some),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}
