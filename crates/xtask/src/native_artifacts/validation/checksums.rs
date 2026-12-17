use crate::{native_artifacts::NativeProvenance, support::sha256_file};
use std::{fs, path::Path};

pub(super) fn checksums(
    archive_path: &Path,
    sidecar_path: &Path,
    expected_archive: &str,
    provenance: &NativeProvenance,
) -> Result<(), String> {
    let actual_sha = sha256_file(archive_path)?;
    if provenance.archive_sha256 != actual_sha {
        return Err(format!(
            "archive SHA256 does not match provenance for {expected_archive}"
        ));
    }
    let expected_sidecar = format!("{actual_sha}  {expected_archive}");
    let sidecar = fs::read_to_string(sidecar_path)
        .map_err(|error| format!("failed to read {}: {error}", sidecar_path.display()))?;
    if sidecar.trim_end() != expected_sidecar {
        return Err(format!("invalid SHA256 sidecar for {expected_archive}"));
    }
    Ok(())
}
