use super::*;
use crate::api::core::materialize::execute_materialization;
pub(in crate::api::core) fn handle_materialize(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Materialize(request) = request else {
        return Err(invalid_request("materialize", request));
    };
    execute_materialization(request, required_runtime("materialize", runtime)?, false)
}

pub(in crate::api::core) fn handle_plan(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Plan(request) = request else {
        return Err(invalid_request("plan", request));
    };
    execute_materialization(request, required_runtime("plan", runtime)?, true)
}
