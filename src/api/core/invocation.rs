use super::*;

impl ApiCore {
    pub(crate) fn execute_invocation(
        &self,
        operation_id: &str,
        invocation: &OperationInvocation,
    ) -> Result<OperationResponse, ApiError> {
        crate::api::syntax::execute(operation_id, invocation, |payload| {
            self.attach_health(payload)
        })
    }
}
