use super::*;
pub(super) fn active_records(
    bundle: &crate::model::Bundle,
    request: &RecallMemoryRequest,
) -> BTreeMap<String, MemoryRecord> {
    bundle
        .concepts
        .iter()
        .filter_map(|concept| record_from_concept(concept).ok())
        .filter(|record| record.status == MemoryStatus::Active)
        .filter(|record| request.kinds.is_empty() || request.kinds.contains(&record.kind))
        .map(|record| (record.concept_id.clone(), record))
        .collect::<BTreeMap<_, _>>()
}
