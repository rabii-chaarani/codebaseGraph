use super::*;
pub(super) fn request(invocation: &OperationInvocation) -> Result<OperationRequest, ApiError> {
    Ok(OperationRequest::Health(HealthRequest {
        confirm_legacy_quiescence: confirm(&invocation.arguments)?,
        repo: invocation.repo.clone(),
        refresh_status: None,
        output_format: invocation.output_format,
    }))
}
pub(super) fn confirm(arguments: &serde_json::Value) -> Result<bool, ApiError> {
    Ok(match arguments.get("confirm_legacy_quiescence") {
        None => false,
        Some(serde_json::Value::Bool(value)) => *value,
        Some(_) => {
            return Err(ApiError::new(
                "invalid_request",
                "confirm_legacy_quiescence must be a boolean",
            ))
        }
    })
}
