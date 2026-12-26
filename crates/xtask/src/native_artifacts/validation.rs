mod checksums;
use crate::native_target::NativeTarget;
use crate::support::all_files_under;
use std::collections::BTreeSet;
use std::path::Path;

mod archive;
mod inventory;
mod provenance;
pub(crate) fn validate_native_artifact_set(
    input: &Path,
    version: &str,
    commit_sha: &str,
) -> Result<(), String> {
    if !input.is_dir() {
        return Err(format!(
            "artifact input is not a directory: {}",
            input.display()
        ));
    }
    let files = all_files_under(input);
    let provenance_files = inventory::find(&files)?;
    let mut validated_targets = BTreeSet::new();
    let mut expected_files = BTreeSet::new();
    for provenance_path in provenance_files {
        let provenance = provenance::read(&provenance_path, version, commit_sha)?;
        let target = NativeTarget::parse(&provenance.target)?;
        if !validated_targets.insert(target) {
            return Err(format!("duplicate provenance target: {}", target.as_str()));
        }
        let (archive_path, sidecar_path) =
            archive::verify(&provenance_path, &provenance, target, version)?;
        expected_files.extend([provenance_path, archive_path, sidecar_path]);
    }
    inventory::verify(validated_targets, files, expected_files)
}
