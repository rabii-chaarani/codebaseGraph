mod record;
mod verify;

pub(super) use self::record::descriptor_bytes;
pub(super) use self::verify::verify_descriptor;

use std::path::Path;

pub(super) fn ordinary_lifecycle_empty(path: &Path) -> Result<bool, String> {
    match descriptor_bytes(path) {
        Ok(Some(bytes)) => verify_descriptor(path, &bytes),
        Ok(None) => Ok(true),
        Err(_) => Ok(false),
    }
}
