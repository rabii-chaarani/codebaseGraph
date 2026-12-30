use super::*;
pub(crate) fn validate_request(request: &OperationRequest) -> Result<(), ApiError> {
    match request {
        OperationRequest::Materialize(request) | OperationRequest::Plan(request) => {
            validate_materialization_fields(&request.mode, "materialization")
        }
        OperationRequest::Refresh(request) => {
            validate_materialization_fields(&request.mode, "refresh")
        }
        OperationRequest::Setup(r)
        | OperationRequest::Reinstall(r)
        | OperationRequest::Uninstall(r) => validate_lifecycle(r, request.operation_name()),
        OperationRequest::InstallMcp(request) => validate_mcp_install(request),
    }
}
