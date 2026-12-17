use super::*;

pub(super) fn postings(first: HeapPosting, heap: &mut BinaryHeap<HeapPosting>) -> Vec<HeapPosting> {
    let document_id = first.document_id;
    let mut postings = vec![first];
    while heap
        .peek()
        .is_some_and(|posting| posting.document_id == document_id)
    {
        if let Some(posting) = heap.pop() {
            postings.push(posting);
        }
    }
    postings
}
pub(super) fn score(
    postings: Vec<HeapPosting>,
    heap: &mut BinaryHeap<HeapPosting>,
    cursors: &mut [PostingCursor],
    length: u32,
    average_length: f64,
) -> Result<f64, NativeError> {
    let mut score = 0.0_f64;
    for posting in postings {
        score += bm25_term_score(
            posting.term_frequency,
            length,
            average_length,
            cursors[posting.cursor_index].idf,
        );
        if let Some(next) = cursors[posting.cursor_index].next()? {
            heap.push(HeapPosting {
                document_id: next.0,
                term_frequency: next.1,
                cursor_index: posting.cursor_index,
            });
        }
    }
    Ok(score)
}
