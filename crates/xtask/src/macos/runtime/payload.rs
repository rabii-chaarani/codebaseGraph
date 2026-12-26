use crate::macos::{CRYPTO_SOURCE_NAME, PAYLOAD_FILES, SSL_SOURCE_NAME};
use std::{fs, path::Path};
pub(super) fn copy(library_dir: &Path, package: &Path) -> Result<(), String> {
    let source_license = library_dir
        .parent()
        .ok_or_else(|| "OpenSSL library directory has no parent for LICENSE.txt".to_string())?
        .join("LICENSE.txt");
    copy_regular_file(
        &library_dir.join(SSL_SOURCE_NAME),
        &package.join(PAYLOAD_FILES[0]),
    )?;
    copy_regular_file(
        &library_dir.join(CRYPTO_SOURCE_NAME),
        &package.join(PAYLOAD_FILES[1]),
    )?;
    copy_regular_file(&source_license, &package.join(PAYLOAD_FILES[2]))?;
    Ok(())
}

fn copy_regular_file(source: &Path, destination: &Path) -> Result<(), String> {
    let metadata = fs::symlink_metadata(source).map_err(|error| {
        format!(
            "required OpenSSL payload is missing at {}: {error}",
            source.display()
        )
    })?;
    if !metadata.file_type().is_file() || metadata.len() == 0 {
        return Err(format!(
            "OpenSSL payload is not a nonempty regular file: {}",
            source.display()
        ));
    }
    crate::copy_file(source, destination)
        .map_err(|error| format!("failed to stage OpenSSL payload: {error}"))
}
