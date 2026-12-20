use super::{AgentMemoryMetadata, MemoryRecord};
pub(super) struct PageContent<'a> {
    pub(super) bundle_id: &'a str,
    pub(super) concept_id: String,
    pub(super) title: &'a str,
    pub(super) description: &'a Option<String>,
    pub(super) body: &'a str,
}
impl PageContent<'_> {
    pub(super) fn into_record(
        self,
        memory_id: String,
        source_path: String,
        metadata: AgentMemoryMetadata,
    ) -> MemoryRecord {
        MemoryRecord {
            bundle_id: self.bundle_id.to_owned(),
            memory_id,
            concept_id: self.concept_id,
            source_path,
            kind: metadata.kind,
            status: metadata.status,
            title: self.title.to_owned(),
            description: self.description.clone(),
            body_markdown: self.body.to_owned(),
            owner: metadata.owner,
            created_at: metadata.created_at,
            last_verified_at: metadata.last_verified_at,
            verified_by: metadata.verified_by,
            review_after: metadata.review_after,
            supersedes: metadata.supersedes,
            superseded_by: metadata.superseded_by,
            sources: metadata.sources,
            history: metadata.history,
        }
    }
}
