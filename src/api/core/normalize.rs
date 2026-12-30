use super::*;
impl ApiCore {
    pub(super) fn prepare(&self, request: &OperationRequest) -> Result<OperationRequest, ApiError> {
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
        let mut request = normalize_request(request);
        if let (Some(refresh), OperationRequest::Health(health)) = (&self.refresh, &mut request) {
            if health.refresh_status.is_none() {
                health.refresh_status = Some(refresh.as_json());
            }
        }
        validate_request(&request)?;
        Ok(request)
    }
}
