use super::*;
impl CodebaseGraphApi<ApiCore> {
    pub(crate) fn prepare_legacy_confirmation_request(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
    ) -> Result<Option<bool>, ApiError> {
        self.core
            .prepare_legacy_confirmation_request(operation_id, invocation)
    }
    pub(crate) fn execute_invocation_with_legacy_confirmation(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
        handled: Option<bool>,
    ) -> Result<OperationResponse, ApiError> {
        self.core
            .execute_invocation_with_legacy_confirmation(operation_id, invocation, handled)
    }

    pub fn execute_invocation(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
    ) -> Result<OperationResponse, ApiError> {
        self.core.execute_invocation(operation_id, invocation)
    }
}
