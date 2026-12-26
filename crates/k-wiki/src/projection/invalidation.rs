use super::*;
impl BundleInvalidation {
    pub fn merge(&mut self, other: Self) {
        self.concept_pages.extend(other.concept_pages);
        self.search_documents.extend(other.search_documents);
        self.backlink_pages.extend(other.backlink_pages);
        self.directory_pages.extend(other.directory_pages);
        self.history_pages.extend(other.history_pages);
        self.outbound_edges.extend(other.outbound_edges);
        self.aggregate_history |= other.aggregate_history;
    }
    pub(super) fn record_concept(&mut self, concept: &ConceptDependency) {
        self.concept_pages.insert(concept.concept_id.clone());
        self.search_documents
            .insert(concept.search_document.clone());

        for target in &concept.outgoing_targets {
            self.backlink_pages.insert(target.clone());
            self.outbound_edges.insert(OutboundEdgeInvalidation {
                source_id: concept.concept_id.clone(),
                target_id: target.clone(),
            });
        }
    }
}
