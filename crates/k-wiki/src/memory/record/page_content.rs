use super::{AgentMemoryMetadata, MemoryRecord};
pub(super) struct PageContent {
    pub(super) bundle_id: String,
    pub(super) concept_id: String,
    pub(super) title: String,
    pub(super) description: Option<String>,
    pub(super) body: String,
}
impl PageContent {
    pub(super) fn into_record(
        self,
        memory_id: String,
        source_path: String,
        metadata: AgentMemoryMetadata,
    ) -> MemoryRecord {
        MemoryRecord {
            bundle_id: self.bundle_id,
            memory_id,
            concept_id: self.concept_id,
            source_path,
            kind: metadata.kind,
            status: metadata.status,
            title: self.title,
            description: self.description,
            body_markdown: self.body,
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
