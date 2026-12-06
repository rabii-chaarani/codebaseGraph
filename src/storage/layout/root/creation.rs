use super::FreshReferenceRoot;
use crate::error::NativeError;
use crate::storage::locks::path_identity;
use std::fs;
use std::path::Path;

pub(crate) fn create_fresh_reference_root(
    path: &Path,
) -> Result<Option<FreshReferenceRoot>, NativeError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    match fs::create_dir(path) {
        Ok(()) => Ok(Some(FreshReferenceRoot {
            path: path.to_owned(),
            identity: path_identity(path)?,
        })),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            fs::symlink_metadata(path)?
                .is_dir()
                .then_some(None)
                .ok_or_else(|| NativeError::InvalidInput("reference_root_not_directory".into()))
        }
        Err(error) => Err(error.into()),
    }
}
