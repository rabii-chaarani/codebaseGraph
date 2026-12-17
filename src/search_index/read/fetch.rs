use super::*;
pub(super) fn fetch(
    offsets: &mut File,
    documents: &mut File,
    candidate: Candidate,
) -> Result<RankedDocument, NativeError> {
    let offset_position = tables::size(
        DOCUMENT_OFFSETS_MAGIC.len(),
        candidate.document_id,
        DOCUMENT_OFFSET_BYTES,
        "search document-offset position overflow",
    )?;
    offsets.seek(SeekFrom::Start(offset_position))?;
    let document_offset = read_u64(offsets)?;
    let document = read_document_at(documents, document_offset, MAX_DOCUMENT_RECORD_BYTES)?;
    Ok(RankedDocument {
        id: document.id,
        node_type: document.node_type,
        index_order: document.index_order as usize,
        layer: document.layer.as_str().to_string(),
        score: candidate.score,
    })
}
