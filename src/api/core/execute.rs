use super::*;
impl ApiCore {
    pub(super) fn execute_inner(
        &self,
        request: &OperationRequest,
    ) -> Result<OperationResponse, ApiError> {
        let request = self.prepare(request)?;
        let operation = self
            .resolve_operation(request.operation_name())
            .ok_or_else(|| {
                ApiError::new(
                    "unsupported_operation",
                    format!("unsupported operation: {}", request.operation_name()),
                )
            })?;
        let runtime = runtime::resolve(&request)?;
        match &request {
            OperationRequest::Materialize(build) => {
                let runtime = handlers::required_runtime("materialize", runtime.as_ref())?;
                execute_isolated_materialization(build, runtime, self.refresh.as_deref())
            }
            _ => dispatch_operation(&request, &operation, runtime.as_ref()),
        }
    }
}
