use super::*;
impl MemoryRecallResult {
    pub(crate) fn from_record(
        record: MemoryRecord,
        score: u32,
        matched_fields: Vec<String>,
        snippet: Option<String>,
    ) -> Self {
        Self {
            bundle_id: record.bundle_id,
            memory_id: record.memory_id,
            concept_id: record.concept_id,
            source_path: record.source_path,
            kind: record.kind,
            status: record.status,
            title: record.title,
            description: record.description,
            body_markdown: record.body_markdown,
            owner: record.owner,
            created_at: record.created_at,
            last_verified_at: record.last_verified_at,
            verified_by: record.verified_by,
            review_after: record.review_after,
            supersedes: record.supersedes,
            superseded_by: record.superseded_by,
            sources: record.sources,
            score,
            matched_fields,
            snippet,
        }
    }
}
