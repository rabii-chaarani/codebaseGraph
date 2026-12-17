use super::*;
impl CoordinatorCodebaseGraphApi {
    pub(crate) fn execute_invocation(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
    ) -> Result<OperationResponse, ApiError> {
        self.client.execute_invocation(operation_id, invocation)
    }

    pub(crate) fn execute_invocation_with_context(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
        context: ExecutionContext,
    ) -> Result<OperationResponse, ApiError> {
        self.client
            .execute_invocation_with_context(operation_id, invocation, context)
    }
}
