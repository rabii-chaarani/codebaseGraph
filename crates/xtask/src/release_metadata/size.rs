use std::{fs, path::Path};

pub(crate) const CRATES_IO_PACKAGE_LIMIT_BYTES: u64 = 10 * 1024 * 1024;

pub(crate) fn verify_crate_size(archive: &Path) -> Result<(), String> {
    let bytes = fs::metadata(archive)
        .map_err(|error| {
            format!(
                "failed to read crate package {}: {error}",
                archive.display()
            )
        })?
        .len();
    validate_crate_size(bytes)?;
    println!("crate package size verified: {bytes} bytes <= {CRATES_IO_PACKAGE_LIMIT_BYTES} bytes");
    Ok(())
}

pub(crate) fn validate_crate_size(bytes: u64) -> Result<(), String> {
    if bytes <= CRATES_IO_PACKAGE_LIMIT_BYTES {
        Ok(())
    } else {
        Err(format!(
            "crate package is {bytes} bytes, exceeding the crates.io limit of {CRATES_IO_PACKAGE_LIMIT_BYTES} bytes"
        ))
    }
}
