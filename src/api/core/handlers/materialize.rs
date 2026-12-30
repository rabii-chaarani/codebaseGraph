use super::*;
pub(in crate::api::core) fn handle_plan(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Plan(request) = request else {
        return Err(invalid_request("plan", request));
    };
    crate::api::core::materialize::execute_plan(request, required_runtime("plan", runtime)?)
}
