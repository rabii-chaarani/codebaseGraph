use super::*;
use crate::api::materialization::{build_request, syntax_plan};
pub(in crate::api::core) fn execute_plan(
    request: &MaterializationRequest,
    runtime: &RepoRuntime,
) -> Result<OperationResponse, ApiError> {
    let materialize_options = MaterializeOptions::from_request(request, runtime, true);
    let native_request = build_request(&materialize_options)
        .map_err(|error| ApiError::new("materialization_build_failed", error))?;
    let response = syntax_plan(&native_request)
        .map_err(|error| ApiError::new("materialization_plan_failed", error.to_string()))?;
    Ok(materialization_operation_response(
        request, runtime, &response, true,
    ))
}
