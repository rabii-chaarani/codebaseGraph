use crate::error::NativeError;
use crate::storage::atomic::sync_dir;
use std::{fs::OpenOptions, path::Path};

pub(in crate::storage::direct) fn sync_parent(path: &Path) -> Result<(), NativeError> {
    let parent = path.parent().ok_or_else(|| {
        NativeError::InvalidInput(format!("path {} has no parent", path.display()))
    })?;
    sync_dir(parent)?;
    if path.exists() {
        OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)?
            .sync_all()?;
    }
    Ok(())
}
