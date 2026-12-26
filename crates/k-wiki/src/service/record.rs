use super::*;
impl LocalWikiService {
    pub(super) fn record_memory(
        &self,
        request: &RecordMemoryRequest,
    ) -> Result<MemoryRecord, WikiApiError> {
        validate_record_request(request)
            .map_err(|message| memory_error("invalid_memory_request", message))?;
        let projection = self.projection()?;
        let bundle = find_bundle(&projection, &request.bundle_id)?;
        check_identity(bundle, request)?;
        let page = memory_page(request)?;
        let result = self
            .authoring()?
            .create_page(page)
            .map_err(authoring_error)?;
        Ok(record_from_request(request, result.source_path))
    }
}
