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

    // Rust's portable file API cannot flush a directory handle on Windows.
    // The file itself is synced before rename.
    #[cfg(not(windows))]
    fs::File::open(path)?.sync_all()?;

    Ok(())
}
