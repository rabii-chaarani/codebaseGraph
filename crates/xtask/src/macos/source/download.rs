use crate::macos::{run, OPENSSL_SHA256, OPENSSL_SOURCE_URL, OPENSSL_VERSION};
use std::{fs, path::Path, process::Command};

pub(super) fn verified(archive: &Path) -> Result<(), String> {
    let mut download = Command::new("curl");
    download.args([
        "--fail",
        "--location",
        "--silent",
        "--show-error",
        "--output",
    ]);
    download.arg(archive).arg(OPENSSL_SOURCE_URL);
    run(&mut download, "OpenSSL source download")?;

    let actual_sha = crate::sha256_file(archive)
        .map_err(|error| format!("failed to hash downloaded OpenSSL source: {error}"))?;
    if actual_sha != OPENSSL_SHA256 {
        return Err(format!(
            "OpenSSL {OPENSSL_VERSION} source SHA-256 mismatch: expected {OPENSSL_SHA256}, got {actual_sha}"
        ));
    }
    Ok(())
}

pub(super) fn license(root: &Path, source: &Path) -> Result<(), String> {
    let license = source.join("LICENSE.txt");
    let license_metadata = fs::symlink_metadata(&license)
        .map_err(|error| format!("verified OpenSSL source has no LICENSE.txt: {error}"))?;
    if !license_metadata.file_type().is_file() || license_metadata.len() == 0 {
        return Err("verified OpenSSL LICENSE.txt is missing or is not a regular file".into());
    }
    crate::copy_file(&license, root.join("LICENSE.txt"))
        .map_err(|error| format!("failed to copy verified OpenSSL license: {error}"))?;
    Ok(())
}
