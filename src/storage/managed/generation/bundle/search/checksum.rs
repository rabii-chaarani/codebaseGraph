use crate::error::NativeError;
use crate::storage::managed::generation::bundle::paths::ensure_regular_file;
use std::path::Path;

pub(super) fn validate_search_checksum(path: &Path, expected: &str) -> Result<(), NativeError> {
    ensure_regular_file(path)?;
    if crate::hash::search_checksum(path)? != expected {
        return Err(NativeError::InvalidInput(format!(
            "managed search sidecar checksum mismatch: {}",
            path.display()
        )));
    }
    Ok(())
}
