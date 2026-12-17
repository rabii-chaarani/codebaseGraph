use super::*;
impl LocalWikiService {
    pub(super) fn search_concepts(&self, request: &SearchConceptsRequest) -> OperationResult {
        let projection = self.projection()?;
        let index = SearchIndex::build(&projection);
        let query = SearchQuery {
            text: request.text.clone(),
            bundle: request.bundle_id.clone(),
            concept_type: request.concept_type.clone(),
            tags: request.tags.clone(),
            limit: request.limit.min(100),
        };
        Ok(WikiOperationResponse::Search(index.search(&query)))
    }
}
