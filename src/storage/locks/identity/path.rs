use super::{native, FileIdentity};
use crate::error::NativeError;
use std::{fs, path::Path};

pub(crate) fn path_identity(path: &Path) -> Result<FileIdentity, NativeError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(NativeError::InvalidInput(format!(
            "symlink_identity: {}",
            path.display()
        )));
    }
    native::path_identity(path, &metadata)
}
