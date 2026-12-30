use super::*;
impl ApiCore {
    pub(super) fn prepare(&self, request: &OperationRequest) -> Result<OperationRequest, ApiError> {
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
