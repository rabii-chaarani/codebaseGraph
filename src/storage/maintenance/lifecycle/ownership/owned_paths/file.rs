use std::fs;
use std::path::Path;

use crate::error::NativeError;

use super::super::invalid;

mod optional;
mod pin;

pub(in crate::storage::maintenance::lifecycle::ownership) use optional::optional_resource_identity;

pub(in crate::storage::maintenance::lifecycle::ownership) fn reject_file_alias(
    path: &Path,
) -> Result<(), NativeError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(invalid("resource_symlink_or_not_file"));
    }
    pin::check(path)?;
    Ok(())
}
