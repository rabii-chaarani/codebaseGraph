use crate::macos::PAYLOAD_FILES;
use std::{fs, path::Path};
pub(super) fn check(package: &Path) -> Result<(), String> {
    let ssl = package.join(PAYLOAD_FILES[0]);
    let crypto = package.join(PAYLOAD_FILES[1]);
    let license = package.join(PAYLOAD_FILES[2]);
    for path in [&ssl, &crypto, &license] {
        let metadata = fs::symlink_metadata(path).map_err(|error| {
            format!("missing macOS package payload {}: {error}", path.display())
        })?;
        if !metadata.file_type().is_file() || metadata.len() == 0 {
            return Err(format!("invalid macOS package payload: {}", path.display()));
        }
    }
    Ok(())
}
