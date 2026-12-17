use super::*;
pub(crate) fn normalize_request(request: &OperationRequest) -> OperationRequest {
    let mut normalized = request.clone();
    match &mut normalized {
        OperationRequest::Search(request) => read_defaults::search(request),
        OperationRequest::Context(request) => read_defaults::context(request),
        OperationRequest::Query(request) => {
            request.statement = request.statement.trim().to_string();
        }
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
        OperationRequest::Catalog { kind, group, .. } => {
            *kind = kind.trim().to_string();
            *group = normalized_optional_string(group.take());
        }
        OperationRequest::Health(_) => {}
    }
    normalized
}
