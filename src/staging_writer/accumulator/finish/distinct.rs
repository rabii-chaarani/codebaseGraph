use super::*;

pub(super) fn edges(accepted_edge_ids: SortedSpool<EdgeIdentity>) -> Result<usize, NativeError> {
    let mut accepted_edge_stream = accepted_edge_ids.finish()?;
    let mut previous_edge_id = None;
    let mut unique_edge_count = 0_usize;
    while let Some(edge) = accepted_edge_stream.next()? {
        if previous_edge_id.as_ref() == Some(&edge.id) {
            continue;
        }
        unique_edge_count = unique_edge_count
            .checked_add(1)
            .ok_or_else(|| NativeError::InvalidInput("unique edge count overflow".to_string()))?;
        previous_edge_id = Some(edge.id);
    }
    Ok(unique_edge_count)
}
