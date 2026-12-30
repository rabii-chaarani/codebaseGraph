use super::*;
use crate::api::syntax;
impl ApiCore {
    pub(crate) fn prepare_legacy_confirmation_request(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
    ) -> Result<Option<bool>, ApiError> {
        if syntax::handles(operation_id) {
            return Ok(None);
        }
        let request = prepare_operation_request(operation_id, invocation)?;
        if !matches!(request, OperationRequest::Health(ref health) if health.confirm_legacy_quiescence)
        {
            return Ok(None);
        }
        Ok(Some(self.maintenance.as_ref().is_some_and(|maintenance| {
            maintenance.request(
                crate::storage::maintenance::collection::scheduler::Trigger::Health,
                true,
            ) == crate::storage::maintenance::collection::scheduler::RequestDisposition::Enqueued
        })))
    }
    pub(crate) fn execute_invocation_with_legacy_confirmation(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
        handled: Option<bool>,
    ) -> Result<OperationResponse, ApiError> {
        if syntax::handles(operation_id) {
            return syntax::execute(operation_id, invocation);
        }
        let request = prepare_operation_request(operation_id, invocation)?;
        self.execute_with_legacy_confirmation(&request, handled)
    }

    pub(crate) fn execute_invocation(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
    ) -> Result<OperationResponse, ApiError> {
        self.execute_invocation_with_legacy_confirmation(operation_id, invocation, None)
    }
}
