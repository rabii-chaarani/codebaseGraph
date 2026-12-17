use super::checksums::checksums;
use crate::native_package::extract_and_validate_native_archive;
use crate::native_target::NativeTarget;
use crate::support::unique_temp_dir;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

use crate::native_artifacts::NativeProvenance;
pub(super) fn verify(
    provenance_path: &Path,
    provenance: &NativeProvenance,
    target: NativeTarget,
    version: &str,
) -> Result<(PathBuf, PathBuf), String> {
    let expected_archive = target.archive_name(version);
    if provenance.archive != expected_archive {
        return Err(format!(
            "provenance archive mismatch for {}: expected {expected_archive}, got {}",
            target.as_str(),
            provenance.archive
        ));
    }
    let parent = provenance_path
        .parent()
        .ok_or_else(|| "provenance file has no parent directory".to_string())?;
    let archive_path = parent.join(&expected_archive);
    let sidecar_path = parent.join(format!("{expected_archive}.sha256"));
    checksums(&archive_path, &sidecar_path, &expected_archive, provenance)?;
    let extracted = unique_temp_dir(&format!("validate_{}", target.as_str()))?;
    let validation = extract_and_validate_native_archive(&archive_path, target, &extracted);
    let _ = fs::remove_dir_all(&extracted);
    validation?;
    Ok((archive_path, sidecar_path))
}
