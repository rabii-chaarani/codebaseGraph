use super::*;
impl LocalWikiService {
    pub(super) fn create_bundle(&self, request: &CreateBundleRequest) -> OperationResult {
        let result = self
            .authoring()?
            .create_bundle(request.clone())
            .map_err(authoring_error)?;
        Ok(WikiOperationResponse::BundleCreated(result))
    }
    pub(super) fn create_page(&self, request: &CreatePageRequest) -> OperationResult {
        let result = self
            .authoring()?
            .create_page(request.clone())
            .map_err(authoring_error)?;
        Ok(WikiOperationResponse::PageCreated(result))
    }
    pub(super) fn populate_page(&self, request: &PopulatePageRequest) -> OperationResult {
        let result = self
            .authoring()?
            .populate_page(request.clone())
            .map_err(authoring_error)?;
        Ok(WikiOperationResponse::PagePopulated(result))
    }
}
