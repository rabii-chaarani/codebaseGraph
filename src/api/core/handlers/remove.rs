use super::*;
use crate::api::lifecycle::{reinstall_repository, uninstall_repository};
pub(in crate::api::core) fn handle_reinstall(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Reinstall(request) = request else {
        return Err(invalid_request("reinstall", request));
    };
    Ok(OperationResponse::from_payload(
        "reinstall",
        OutputFormat::Typed,
        reinstall_repository(request, required_runtime("reinstall", runtime)?)?,
    ))
}

pub(in crate::api::core) fn handle_uninstall(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Uninstall(request) = request else {
        return Err(invalid_request("uninstall", request));
    };
    Ok(OperationResponse::from_payload(
        "uninstall",
        OutputFormat::Typed,
        uninstall_repository(request, required_runtime("uninstall", runtime)?)?,
    ))
}
