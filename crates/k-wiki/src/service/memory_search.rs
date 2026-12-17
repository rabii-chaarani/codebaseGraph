use super::*;
pub(super) fn search_records(
    projection: &WikiProjection,
    mut records: BTreeMap<String, MemoryRecord>,
    request: &RecallMemoryRequest,
) -> Vec<MemoryRecallResult> {
    let mut index = SearchIndex::build(projection);
    index.documents.retain(|document| {
        document.bundle_id == request.bundle_id && records.contains_key(&document.concept_id)
    });
    index
        .search(&query_for(request))
        .into_iter()
        .filter_map(|result| {
            records.remove(&result.concept_id).map(|record| {
                MemoryRecallResult::from_record(
                    record,
                    result.score,
                    result.matched_fields,
                    result.snippet,
                )
            })
        })
        .collect()
}
