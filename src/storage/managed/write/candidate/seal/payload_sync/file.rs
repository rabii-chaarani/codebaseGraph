use crate::error::NativeError;
use std::{
    fs::{self, OpenOptions},
    io::ErrorKind,
    path::Path,
};

pub(super) fn sync_candidate_payload(path: &Path, root: &Path) -> Result<(), NativeError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => validate_and_sync_payload(path, root, &metadata),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn validate_and_sync_payload(
    path: &Path,
    _root: &Path,
    metadata: &fs::Metadata,
) -> Result<(), NativeError> {
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(NativeError::InvalidInput(format!(
            "expected regular managed candidate payload {}",
            path.display()
        )));
    }
    #[cfg(test)]
    crate::storage::managed::faults::check_root_sync_fault(_root)?;
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)?
        .sync_all()?;
    Ok(())
}
