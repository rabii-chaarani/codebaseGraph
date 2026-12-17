use super::*;
pub(super) fn operation_requires_graph_write(request: &OperationRequest) -> bool {
    matches!(
        request,
        OperationRequest::Materialize(_)
            | OperationRequest::Setup(_)
            | OperationRequest::Refresh(_)
    )
}

pub(super) fn operation_may_replace_graph_state(request: &OperationRequest) -> bool {
    operation_requires_graph_write(request)
        || matches!(
            request,
            OperationRequest::Reinstall(_) | OperationRequest::Uninstall(_)
        )
}
