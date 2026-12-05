use std::path::{Path, PathBuf};

use crate::error::NativeError;

pub(super) fn canonical_parent(database: &Path) -> Result<PathBuf, NativeError> {
    let absolute = if database.is_absolute() {
        database.to_path_buf()
    } else {
        std::env::current_dir()?.join(database)
    };
    Ok(std::fs::canonicalize(absolute.parent().ok_or_else(
        || NativeError::InvalidInput("generation_parent_missing".into()),
    )?)?)
}
