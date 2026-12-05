use sha2::{Digest, Sha256};
use std::path::Path;

/// Derive the persistent fingerprint from the configured path spelling.
pub(super) fn key(database: &Path, manifest: &Path) -> String {
    let mut digest = Sha256::new();
    digest.update(database.to_string_lossy().as_bytes());
    digest.update([0]);
    digest.update(manifest.to_string_lossy().as_bytes());
    let hex: String = digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    hex[..16].to_string()
}
