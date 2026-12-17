use super::*;
use crate::api::refresh::RefreshState;
use crate::materialization_worker::execute_explicit_worker;
pub(in crate::api::core) fn execute_isolated_materialization(
    request: &MaterializationRequest,
    runtime: &RepoRuntime,
    refresh: Option<&RefreshState>,
) -> Result<OperationResponse, ApiError> {
    reject_legacy_write_operation(runtime)?;
    let options = MaterializeOptions::from_request(request, runtime, false);
    let response = execute_explicit_worker(&options, |pid| {
        if let Some(refresh) = refresh {
            refresh.set_worker_pid(pid);
        }
    })
    .map_err(materialization_api_error)?;
    Ok(materialization_operation_response(
        request, runtime, &response, false,
    ))
}
