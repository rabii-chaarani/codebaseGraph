use super::*;
pub(super) fn validate_metadata(
    database_path: &Path,
    metadata: &SearchBackendMetadata,
    checksums: bool,
) -> Result<(), NativeError> {
    if metadata.backend != BACKEND_NAME || metadata.format_version != FORMAT_VERSION as u64 {
        return Err(invalid("unsupported search sidecar backend metadata"));
    }
    let metadata_path = sidecar_path(database_path, METADATA_SUFFIX);
    if fs::metadata(&metadata_path)?.len() > MAX_METADATA_BYTES {
        return Err(invalid("search sidecar metadata exceeds the read limit"));
    }
    let file_metadata: SidecarFileMetadata = serde_json::from_slice(&fs::read(metadata_path)?)?;

    compare::metadata(&file_metadata, metadata)?;
    files::check(database_path, metadata, checksums)
}
