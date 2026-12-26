use super::*;
use crate::api::core::materialize::reject_legacy_write_operation;
use crate::api::lifecycle::{install_mcp_client, refresh_repository};
pub(in crate::api::core) fn handle_mcp_install(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::InstallMcp(request) = request else {
        return Err(invalid_request("mcp-install", request));
    };
    Ok(OperationResponse::from_payload(
        "mcp-install",
        OutputFormat::Typed,
        install_mcp_client(request, required_runtime("mcp-install", runtime)?)?,
    ))
}

pub(in crate::api::core) fn handle_refresh(
    request: &OperationRequest,
    runtime: Option<&RepoRuntime>,
) -> Result<OperationResponse, ApiError> {
    let OperationRequest::Refresh(request) = request else {
        return Err(invalid_request("refresh", request));
    };
    let runtime = required_runtime("refresh", runtime)?;
    reject_legacy_write_operation(runtime)?;
    Ok(OperationResponse::from_payload(
        "refresh",
        OutputFormat::Typed,
        refresh_repository(request, runtime)?,
    ))
}
