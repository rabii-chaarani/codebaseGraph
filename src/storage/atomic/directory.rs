use crate::error::NativeError;
use std::{fs, path::Path};

pub(crate) fn sync_dir(path: &Path) -> Result<(), NativeError> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_dir() {
        return Err(NativeError::InvalidInput(format!(
            "path {} is not a directory",
            path.display()
        )));
    }

    super::native::sync_directory(path)?;
    Ok(())
}
