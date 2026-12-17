use super::*;

pub(super) fn check(
    postings: &mut File,
    entry: &crate::search_index::model::LexiconEntry,
    metadata: &SearchBackendMetadata,
) -> Result<(), NativeError> {
    postings.seek(SeekFrom::Start(entry.postings_offset))?;
    let mut previous_document = None;
    for _ in 0..entry.document_frequency {
        let document_id = read_u64(postings)?;
        let term_frequency = read_u32(postings)?;
        if document_id >= metadata.document_count || term_frequency == 0 {
            return Err(invalid("search posting contains invalid values"));
        }
        if previous_document.is_some_and(|previous| previous >= document_id) {
            return Err(invalid("search postings are not strictly document-sorted"));
        }
        previous_document = Some(document_id);
    }
    Ok(())
}
