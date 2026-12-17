use super::*;
impl LocalWikiService {
    pub(super) fn list_bundles(&self, _: &ListBundlesRequest) -> OperationResult {
        let projection = self.projection()?;
        Ok(WikiOperationResponse::Bundles(
            projection.bundles.iter().map(BundleSummary::from).collect(),
        ))
    }
    pub(super) fn get_directory(&self, request: &GetDirectoryRequest) -> OperationResult {
        let projection = self.projection()?;
        let directory = projection
            .bundles
            .iter()
            .find(|bundle| bundle.id == request.bundle_id)
            .and_then(|bundle| {
                bundle
                    .directories
                    .iter()
                    .find(|directory| directory.path == request.path)
            })
            .cloned()
            .ok_or_else(|| WikiApiError::new("concept_not_found", "directory was not found"))?;
        Ok(WikiOperationResponse::Directory(directory))
    }
    pub(super) fn get_concept(&self, request: &GetConceptRequest) -> OperationResult {
        let projection = self.projection()?;
        let concept = find_concept(&projection, &request.bundle_id, &request.concept_id)?;
        Ok(WikiOperationResponse::Concept(concept.clone()))
    }
}
