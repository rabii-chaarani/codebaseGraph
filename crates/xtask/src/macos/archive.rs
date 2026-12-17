mod entry;
mod inventory;
mod path;
mod pax;
mod unpack;
use super::SOURCE_TOP;

pub(super) use path::validate_path;
use std::{fs, path::Path};

pub(super) fn extract_verified_source(
    archive_path: &Path,
    root: &Path,
    source: &Path,
) -> Result<(), String> {
    inventory::validate(archive_path)?;
    unpack::unpack(archive_path, root)?;
    fs::rename(root.join(SOURCE_TOP), source).map_err(|error| {
        format!(
            "failed to place OpenSSL source at {}: {error}",
            source.display()
        )
    })
}
