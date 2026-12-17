use super::*;
impl Ord for HeapPosting {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .document_id
            .cmp(&self.document_id)
            .then_with(|| other.cursor_index.cmp(&self.cursor_index))
    }
}

impl PartialOrd for HeapPosting {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
pub(super) fn candidate_order(left: &Candidate, right: &Candidate) -> Ordering {
    right
        .score
        .partial_cmp(&left.score)
        .unwrap_or(Ordering::Equal)
        .then_with(|| left.index_order.cmp(&right.index_order))
        .then_with(|| left.document_id.cmp(&right.document_id))
}

pub(super) fn retain_best(best: &mut Vec<Candidate>, candidate: Candidate, limit: usize) {
    best.push(candidate);
    if best.len() <= limit {
        return;
    }
    if let Some(worst) = best
        .iter()
        .enumerate()
        .max_by(|(_, left), (_, right)| candidate_order(left, right))
        .map(|(index, _)| index)
    {
        best.swap_remove(worst);
    }
}
