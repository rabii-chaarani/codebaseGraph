use super::*;
pub(super) fn search_backend_metadata(
    manifest_path: &Path,
) -> Result<Option<SearchBackendMetadata>, String> {
    if !manifest_path.is_file() {
        return Ok(None);
    }
    let manifest: serde_json::Value = serde_json::from_slice(
        &std::fs::read(manifest_path)
            .map_err(|error| format!("failed to read graph manifest: {error}"))?,
    )
    .map_err(|error| format!("failed to parse graph manifest: {error}"))?;
    manifest
        .get("search_backend")
        .filter(|value| !value.is_null())
        .cloned()
        .map(serde_json::from_value)
        .transpose()
        .map_err(|error| format!("failed to parse search backend metadata: {error}"))
}
