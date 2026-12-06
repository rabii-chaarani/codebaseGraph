use std::path::{Path, PathBuf};

use crate::error::NativeError;

pub(in crate::storage::maintenance::lifecycle::ownership) fn absolute(
    path: &Path,
) -> Result<PathBuf, NativeError> {
    Ok(if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()?.join(path)
    })
}
