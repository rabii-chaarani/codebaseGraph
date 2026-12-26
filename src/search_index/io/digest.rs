use super::*;
use std::path::Path;
pub(in crate::search_index) fn sha256_file(path: &Path) -> Result<String, NativeError> {
    Ok(crate::hash::search_checksum(path)?)
}
