use super::*;
pub(in crate::api::core) fn required_runtime<'a>(
    operation: &str,
    runtime: Option<&'a RepoRuntime>,
) -> Result<&'a RepoRuntime, ApiError> {
    runtime.ok_or_else(|| {
        ApiError::new(
            "runtime_resolution_failed",
            format!("{operation} operation requires a repository selector"),
        )
    })
}

pub(super) fn invalid_request(expected: &str, request: &OperationRequest) -> ApiError {
    ApiError::new(
        "invalid_operation_request",
        format!(
            "operation handler expected {expected}, received {}",
            request.operation_name()
        ),
    )
}
