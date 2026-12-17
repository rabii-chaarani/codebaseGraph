use crate::{
    native_artifacts::NativeProvenance, native_target::NativeTarget, support::sha256_file,
};
use std::{fs, path::Path};

pub(super) fn write_provenance(
    archive_path: &Path,
    archive_name: String,
    output: &Path,
    version: &str,
    commit_sha: &str,
    target: NativeTarget,
) -> Result<(), String> {
    let archive_sha256 = sha256_file(archive_path)?;
    fs::write(
        output.join(format!("{archive_name}.sha256")),
        format!("{archive_sha256}  {archive_name}\n"),
    )
    .map_err(|error| error.to_string())?;
    let provenance = NativeProvenance {
        schema_version: 1,
        commit_sha: commit_sha.to_string(),
        version: version.to_string(),
        target: target.as_str().to_string(),
        archive: archive_name,
        archive_sha256,
    };
    fs::write(
        output.join("provenance.json"),
        serde_json::to_vec_pretty(&provenance).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;
    Ok(())
}
