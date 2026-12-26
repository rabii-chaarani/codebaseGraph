use super::*;

pub(super) fn size(
    header: usize,
    count: u64,
    width: u64,
    message: &str,
) -> Result<u64, NativeError> {
    count
        .checked_mul(width)
        .and_then(|bytes| bytes.checked_add(header as u64))
        .ok_or_else(|| invalid(message))
}
pub(super) fn validate(
    offsets: &File,
    lengths: &File,
    metadata: &SearchBackendMetadata,
) -> Result<(), NativeError> {
    let expected_offsets = size(
        DOCUMENT_OFFSETS_MAGIC.len(),
        metadata.document_count,
        DOCUMENT_OFFSET_BYTES,
        "search document-offset size overflow",
    )?;
    let expected_lengths = size(
        DOCUMENT_LENGTHS_MAGIC.len(),
        metadata.document_count,
        DOCUMENT_STAT_BYTES,
        "search document-length size overflow",
    )?;
    if offsets.metadata()?.len() != expected_offsets {
        return Err(invalid("search document-offset table has invalid length"));
    }
    if lengths.metadata()?.len() != expected_lengths {
        return Err(invalid("search document-length table has invalid length"));
    }
    Ok(())
}
