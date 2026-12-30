use super::*;
impl ApiCore {
    pub(super) fn execute_with_legacy_confirmation(
        &self,
        request: &OperationRequest,
        handled_confirmation: Option<bool>,
    ) -> Result<OperationResponse, ApiError> {
        check_typed_request(request)?;
        if crate::api::syntax_v6() {
            return self
                .execute_inner(request)
                .map(|response| present_operation_response(response, request.output_format()));
        }
        self.complete_legacy(request, handled_confirmation)
    }
    fn complete_legacy(
        &self,
        request: &OperationRequest,
        handled_confirmation: Option<bool>,
    ) -> Result<OperationResponse, ApiError> {
        let confirmation =
            matches!(request, OperationRequest::Health(health) if health.confirm_legacy_quiescence);
        let confirmation_unbound = self.unbound(request, confirmation, handled_confirmation);
        // execute_inner owns all read/producer/runtime resources. Its return
        // or unwind releases them before a completion opportunity is requested.
        let mut completion = MaintenanceCompletion {
            client: self.maintenance.as_ref(),
        };
        let mut result = self.execute_inner(request);
        completion.request();
        let mut summary = self.summary(request, confirmation);
        if confirmation_unbound {
            if let Some(projection) = summary.as_mut() {
                summary::mark_unbound(projection);
            }
        }
        if let (Ok(response), Some(projection)) = (&mut result, summary.as_ref()) {
            if projects(request) {
                attach_maintenance_projection(response, &projection.summary);
            }
        }
        result.map(|response| present_operation_response(response, request.output_format()))
    }
}
pub(super) fn projects(request: &OperationRequest) -> bool {
    matches!(
        request,
        OperationRequest::Health(_)
            | OperationRequest::Materialize(_)
            | OperationRequest::Refresh(_)
    )
}

fn check_typed_request(request: &OperationRequest) -> Result<(), ApiError> {
    if crate::api::syntax_v6()
        && matches!(
            request,
            OperationRequest::Health(_)
                | OperationRequest::Search(_)
                | OperationRequest::Context(_)
                | OperationRequest::Query(_)
                | OperationRequest::Catalog { .. }
        )
    {
        return Err(ApiError::new(
            "unsupported_operation",
            "use syntax OperationInvocation for graph reads",
        ));
    }
    Ok(())
}
