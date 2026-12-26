use crate::error::NativeError;
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

pub(in crate::storage::direct) fn sha256_path(path: &Path) -> Result<String, NativeError> {
    let bytes = fs::read(path)?;
    let mut digest = Sha256::new();
    digest.update(bytes);
    Ok(digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

pub(in crate::storage::direct) fn validate_checksum(
    path: &Path,
    expected: &str,
    label: &str,
) -> Result<(), NativeError> {
    let actual = sha256_path(path)?;
    if actual == expected {
        Ok(())
    } else {
        Err(NativeError::InvalidInput(format!(
            "{label} checksum mismatch for {}",
            path.display()
        )))
    }
}
