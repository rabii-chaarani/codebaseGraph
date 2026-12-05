use crate::error::NativeError;
use crate::storage::atomic::sync_dir;
use std::path::Path;

pub(super) fn sync_generation_and_parent(path: &Path) -> Result<(), NativeError> {
    let parent = path.parent().ok_or_else(|| {
        NativeError::InvalidInput(format!("path {} has no parent", path.display()))
    })?;
    sync_dir(path)?;
    sync_dir(parent)?;
    Ok(())
}
