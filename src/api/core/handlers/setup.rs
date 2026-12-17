use super::*;
use crate::api::{core::materialize::reject_legacy_write_operation, lifecycle::setup_repository};
pub(in crate::api::core) fn handle_setup(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Setup(request) = request else {
        return Err(invalid_request("setup", request));
    };
    let runtime = required_runtime("setup", runtime)?;
    reject_legacy_write_operation(runtime)?;
    Ok(OperationResponse::from_payload(
        "setup",
        OutputFormat::Typed,
        setup_repository(request, runtime)?,
    ))
}
