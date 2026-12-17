use super::*;

pub(super) fn metadata(
    file_metadata: &SidecarFileMetadata,
    metadata: &SearchBackendMetadata,
) -> Result<(), NativeError> {
    if file_metadata.backend != metadata.backend
        || file_metadata.format_version != metadata.format_version
        || file_metadata.document_count != metadata.document_count
        || file_metadata.term_count != metadata.term_count
        || file_metadata.total_tokens != metadata.total_tokens
    {
        return Err(invalid(
            "search sidecar file metadata does not match manifest metadata",
        ));
    }
    Ok(())
}
