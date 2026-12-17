use super::*;
impl LocalWikiService {
    pub(super) fn recall_memory(
        &self,
        request: &RecallMemoryRequest,
    ) -> Result<Vec<MemoryRecallResult>, WikiApiError> {
        if request.bundle_id.trim().is_empty() {
            return Err(WikiApiError::new(
                "invalid_memory_request",
                "bundle_id must not be empty",
            ));
        }
        let projection = self.projection()?;
        let bundle = find_bundle(&projection, &request.bundle_id)?;
        let records = active_records(bundle, request);
        Ok(search_records(&projection, records, request))
    }
}
