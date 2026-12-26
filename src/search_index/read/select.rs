use super::*;

pub(super) fn best(
    database_path: &Path,
    metadata: &SearchBackendMetadata,
    requested_layer: SearchLayer,
    limit: usize,
    cursors: &mut [PostingCursor],
) -> Result<Vec<Candidate>, NativeError> {
    let mut heap = cursors::initialize(cursors)?;
    let (mut lengths, average_length) = lengths::open(database_path, metadata)?;
    let mut best = Vec::new();
    while let Some(first) = heap.pop() {
        let document_id = first.document_id;
        let postings = group::postings(first, &mut heap);

        let stat = lengths::stat(&mut lengths, document_id)?;
        let score = group::score(postings, &mut heap, cursors, stat.length, average_length)?;
        if stat.layer == requested_layer {
            retain_best(
                &mut best,
                candidate(document_id, stat.index_order, score),
                limit,
            );
        }
    }
    best.sort_by(candidate_order);
    Ok(best)
}
fn candidate(document_id: u64, index_order: u32, score: f64) -> Candidate {
    Candidate {
        document_id,
        index_order,
        score: round6(score),
    }
}
