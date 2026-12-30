use super::*;
pub(crate) fn normalize_request(request: &OperationRequest) -> OperationRequest {
    let mut normalized = request.clone();
    match &mut normalized {
        OperationRequest::Materialize(request) | OperationRequest::Plan(request) => {
            normalize_materialization(request);
        }
        OperationRequest::Setup(request)
        | OperationRequest::Reinstall(request)
        | OperationRequest::Uninstall(request) => {
            normalize_lifecycle(request);
        }
        OperationRequest::InstallMcp(request) => normalize_mcp_install(request),
        OperationRequest::Refresh(request) => normalize_refresh(request),
    }
    normalized
}
