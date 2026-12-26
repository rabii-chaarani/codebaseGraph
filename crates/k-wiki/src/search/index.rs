use super::*;
impl SearchIndex {
    pub fn build(projection: &WikiProjection) -> Self {
        let mut documents = projection
            .bundles
            .iter()
            .flat_map(|bundle| {
                bundle.concepts.iter().map(|concept| SearchDocument {
                    bundle_id: bundle.id.clone(),
                    concept_id: concept.id.clone(),
                    concept_type: concept.concept_type.clone(),
                    title: concept.display_title().to_string(),
                    description: concept.description.clone(),
                    tags: concept.tags.clone(),
                    source_path: concept.source_path.clone(),
                    headings: concept.headings.clone(),
                    body_markdown: concept.body_markdown.clone(),
                    citations: concept.citations.clone(),
                    scalar_extensions: scalar_extension_terms(concept),
                })
            })
            .collect::<Vec<_>>();
        documents.sort_by(|left, right| {
            (&left.bundle_id, &left.concept_id, &left.source_path).cmp(&(
                &right.bundle_id,
                &right.concept_id,
                &right.source_path,
            ))
        });

        Self { documents }
    }

    pub fn search(&self, query: &SearchQuery) -> Vec<SearchResult> {
        let normalized_query = normalize_text(&query.text);
        if normalized_query.is_empty() {
            return Vec::new();
        }

        let filters = SearchFilters::from_query(query);
        let tokens = tokenize(&query.text);
        let limit = if query.limit == 0 { 20 } else { query.limit };

        let mut results = self
            .documents
            .iter()
            .filter(|document| filters.matches(document))
            .filter_map(|document| score_document(document, &normalized_query, &tokens))
            .collect::<Vec<_>>();

        results.sort_by(|left, right| {
            right
                .score
                .cmp(&left.score)
                .then_with(|| left.bundle_id.cmp(&right.bundle_id))
                .then_with(|| left.concept_id.cmp(&right.concept_id))
                .then_with(|| left.title.cmp(&right.title))
        });
        results.truncate(limit);
        results
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec_pretty(self)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(bytes)
    }
}
