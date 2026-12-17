use super::*;
impl LocalWikiService {
    pub(super) fn get_backlinks(&self, request: &GetBacklinksRequest) -> OperationResult {
        let projection = self.projection()?;
        let concept = find_concept(&projection, &request.bundle_id, &request.concept_id)?;
        Ok(WikiOperationResponse::Backlinks(concept.backlinks.clone()))
    }
    pub(super) fn get_neighborhood(&self, request: &GetNeighborhoodRequest) -> OperationResult {
        let projection = self.projection()?;
        let concept = find_concept(&projection, &request.bundle_id, &request.concept_id)?;
        let limit = request.limit.clamp(1, 100);
        Ok(WikiOperationResponse::Neighborhood(NeighborhoodResponse {
            concept_id: concept.id.clone(),
            outgoing: concept.outbound_links.iter().take(limit).cloned().collect(),
            backlinks: concept.backlinks.iter().take(limit).cloned().collect(),
            graph_context: Some(crate::api::GraphContextSummary {
                status: GraphContextStatus::Disabled,
                items: Vec::new(),
            }),
        }))
    }
}
