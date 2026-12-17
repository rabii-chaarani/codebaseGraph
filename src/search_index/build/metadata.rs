use super::*;

pub(super) fn finish(
    request: SearchIndexBuildRequest<'_>,
    document_count: u64,
    total_tokens: u64,
    occurrences: &mut OccurrenceSorter,
) -> Result<SearchIndexBuildResult, NativeError> {
    let occurrence_path = occurrences.finish()?;
    let (term_count, final_spill_bytes) = write_final_index(request.db_path, &occurrence_path)?;
    fs::remove_file(&occurrence_path)?;

    let metadata = metadata(request, document_count, total_tokens, term_count)?;
    let spill_bytes = occurrences
        .spill_bytes
        .checked_add(final_spill_bytes)
        .ok_or_else(|| NativeError::InvalidInput("search spill byte count overflow".to_string()))?;
    Ok(SearchIndexBuildResult {
        metadata,
        spill_bytes,
        high_water_bytes: occurrences.high_water_bytes as u64,
    })
}

fn metadata(
    request: SearchIndexBuildRequest<'_>,
    document_count: u64,
    total_tokens: u64,
    term_count: u64,
) -> Result<SearchBackendMetadata, NativeError> {
    let file_metadata = SidecarFileMetadata {
        backend: BACKEND_NAME.to_string(),
        format_version: FORMAT_VERSION as u64,
        document_count,
        term_count,
        total_tokens,
    };
    let metadata_path = sidecar_path(request.db_path, METADATA_SUFFIX);
    fs::write(
        &metadata_path,
        format!("{}\n", serde_json::to_string_pretty(&file_metadata)?),
    )?;

    let files = checksums::checksums(request.db_path)?;
    Ok(SearchBackendMetadata {
        backend: BACKEND_NAME.into(),
        format_version: FORMAT_VERSION as u64,
        files,
        document_count,
        term_count,
        total_tokens,
    })
}
