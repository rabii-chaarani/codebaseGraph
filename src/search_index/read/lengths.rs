use super::*;
pub(super) fn open(
    database_path: &Path,
    metadata: &SearchBackendMetadata,
) -> Result<(File, f64), NativeError> {
    let mut lengths = File::open(sidecar_path(database_path, DOCUMENT_LENGTHS_SUFFIX))?;
    read_magic(&mut lengths, DOCUMENT_LENGTHS_MAGIC)?;
    let average_length = if metadata.document_count == 0 {
        0.0
    } else {
        metadata.total_tokens as f64 / metadata.document_count as f64
    };
    Ok((lengths, average_length))
}
pub(super) fn stat(lengths: &mut File, id: u64) -> Result<DocumentStat, NativeError> {
    read_document_stat_at(lengths, DOCUMENT_LENGTHS_MAGIC.len() as u64, id)
}
