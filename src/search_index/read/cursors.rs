use super::*;

pub(super) fn open(
    database_path: &Path,
    metadata: &SearchBackendMetadata,
    lexicon_entries: &BTreeMap<String, crate::search_index::model::LexiconEntry>,
) -> Result<Vec<PostingCursor>, NativeError> {
    let postings_path = sidecar_path(database_path, POSTINGS_SUFFIX);
    let mut cursors = Vec::new();
    for entry in lexicon_entries.values() {
        cursors.push(PostingCursor::open(
            &postings_path,
            entry.postings_offset,
            entry.document_frequency,
            inverse_document_frequency(metadata.document_count, entry.document_frequency),
        )?);
    }
    Ok(cursors)
}
pub(super) fn initialize(
    cursors: &mut [PostingCursor],
) -> Result<BinaryHeap<HeapPosting>, NativeError> {
    let mut heap = BinaryHeap::new();
    for (cursor_index, cursor) in cursors.iter_mut().enumerate() {
        if let Some(posting) = cursor.next()? {
            heap.push(HeapPosting {
                document_id: posting.0,
                term_frequency: posting.1,
                cursor_index,
            });
        }
    }
    Ok(heap)
}
