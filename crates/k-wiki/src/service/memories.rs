use super::*;
impl LocalWikiService {
    pub(super) fn on_record_memory(&self, request: &RecordMemoryRequest) -> OperationResult {
        Ok(WikiOperationResponse::MemoryRecorded(
            self.record_memory(request)?,
        ))
    }
    pub(super) fn on_recall_memory(&self, request: &RecallMemoryRequest) -> OperationResult {
        Ok(WikiOperationResponse::MemoryRecalled(
            self.recall_memory(request)?,
        ))
    }
    pub(super) fn on_transition_memory(
        &self,
        request: &TransitionMemoryRequest,
    ) -> OperationResult {
        Ok(WikiOperationResponse::MemoryTransitioned(
            self.transition_memory(request)?,
        ))
    }
}
