use super::*;
impl ApiCore {
    pub(super) fn prepare(&self, request: &OperationRequest) -> Result<OperationRequest, ApiError> {
        let request = normalize_request(request);
        validate_destination(&request)?;
        validate_request(&request)?;
        Ok(request)
    }
}

fn validate_destination(request: &OperationRequest) -> Result<(), ApiError> {
    let fts = match request {
        OperationRequest::Materialize(r) | OperationRequest::Plan(r) => r.include_fts,
        OperationRequest::Setup(r)
        | OperationRequest::Reinstall(r)
        | OperationRequest::Uninstall(r) => r.include_fts,
        OperationRequest::Refresh(r) => r.include_fts,
        OperationRequest::InstallMcp(_) => false,
    };
    if fts {
        return Err(ApiError::new(
            "unsupported_operation",
            "FTS is not supported by syntax generations",
        ));
    }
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
