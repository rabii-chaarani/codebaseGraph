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
        let response = if self.isolate_materialization {
            match (&request, runtime.as_ref()) {
                (OperationRequest::Materialize(request), Some(runtime)) => {
                    execute_isolated_materialization(request, runtime, self.refresh.as_deref())?
                }
                _ => dispatch_operation(&request, &operation, runtime.as_ref())?,
            }
        } else {
            dispatch_operation(&request, &operation, runtime.as_ref())?
        };
        Ok(response)
    }
}
