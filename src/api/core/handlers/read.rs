use super::*;
use crate::api::core::health::execute_health;
use crate::api::core::read::{execute_context, execute_query, execute_search};
pub(in crate::api::core) fn handle_health(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Health(request) = request else {
        return Err(invalid_request("health", request));
    };
    execute_health(request, required_runtime("health", runtime)?)
}

pub(in crate::api::core) fn handle_search(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Search(request) = request else {
        return Err(invalid_request("search", request));
    };
    execute_search(request, required_runtime("search", runtime)?)
}

pub(in crate::api::core) fn handle_context(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Context(request) = request else {
        return Err(invalid_request("context", request));
    };
    execute_context(request, required_runtime("context", runtime)?)
}

pub(in crate::api::core) fn handle_query(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Query(request) = request else {
        return Err(invalid_request("query", request));
    };
    execute_query(request, required_runtime("query", runtime)?)
}
