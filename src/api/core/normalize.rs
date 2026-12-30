use super::*;
impl ApiCore {
    pub(super) fn prepare(&self, request: &OperationRequest) -> Result<OperationRequest, ApiError> {
        let mut request = normalize_request(request);
        if let (Some(refresh), OperationRequest::Health(health)) = (&self.refresh, &mut request) {
            if health.refresh_status.is_none() {
                health.refresh_status = Some(refresh.as_json());
            }
        }
        if crate::api::syntax_v6() {
            validate_destination(&request)?;
        }
        validate_request(&request)?;
        Ok(request)
    }
}

fn validate_destination(request: &OperationRequest) -> Result<(), ApiError> {
    if let Some(selector) = request.repo_selector() {
        crate::api::syntax::check_selector(selector)?;
    }
    if matches!(request,OperationRequest::Materialize(r)|OperationRequest::Plan(r) if r.native_request_path.is_some())
    {
        return Err(ApiError::new(
            "unsupported_operation",
            "legacy native requests cannot target a syntax store",
        ));
    }
    Ok(())
}
