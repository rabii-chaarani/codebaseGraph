use super::*;

pub(super) fn validate(
    metadata: &SearchBackendMetadata,
    offsets: &mut File,
    lengths: &mut File,
    documents: &mut File,
) -> Result<(), NativeError> {
    for document_id in 0..metadata.document_count {
        let offset = read_u64(offsets)?;
        let stat =
            read_document_stat_at(lengths, DOCUMENT_LENGTHS_MAGIC.len() as u64, document_id)?;
        let document = read_document_at(documents, offset, MAX_DOCUMENT_RECORD_BYTES)?;
        if document.index_order != stat.index_order || document.layer != stat.layer {
            return Err(invalid(
                "search document metadata does not match length table",
            ));
        }
    }
    Ok(())
}
