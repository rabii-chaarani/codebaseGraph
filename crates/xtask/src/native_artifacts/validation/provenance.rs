use std::fs;
use std::path::Path;

use crate::native_artifacts::NativeProvenance;
pub(super) fn read(
    provenance_path: &Path,
    version: &str,
    commit_sha: &str,
) -> Result<NativeProvenance, String> {
    let provenance: NativeProvenance =
        serde_json::from_slice(&fs::read(provenance_path).map_err(|error| error.to_string())?)
            .map_err(|error| format!("invalid {}: {error}", provenance_path.display()))?;
    if provenance.schema_version != 1 {
        return Err(format!(
            "unsupported provenance schema: {}",
            provenance.schema_version
        ));
    }
    if provenance.commit_sha != commit_sha || provenance.version != version {
        return Err(format!(
            "mixed release provenance in {}: expected {commit_sha}/{version}, got {}/{}",
            provenance_path.display(),
            provenance.commit_sha,
            provenance.version
        ));
    }
    Ok(provenance)
}
