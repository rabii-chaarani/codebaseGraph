use super::*;
use crate::api::materialization::plan_materialization_payload;
use crate::protocol::NativeSyntaxMaterializationResponse;
pub(super) fn materialization_operation_response(
    request: &MaterializationRequest,
    runtime: &RepoRuntime,
    response: &NativeSyntaxMaterializationResponse,
    dry_plan: bool,
) -> OperationResponse {
    let output_format = request.output_format;
    let payload = materialization_payload(request, response, &runtime.manifest_path, dry_plan);
    let mut operation_response = OperationResponse::from_payload(
        if dry_plan { "plan" } else { "materialize" },
        output_format,
        payload,
    );
    operation_response.diagnostics = response.diagnostics.clone();
    operation_response
}

pub(super) fn materialization_api_error(message: String) -> ApiError {
    ApiError::new("materialization_failed", message)
}

pub(super) fn materialization_payload(
    request: &MaterializationRequest,
    response: &NativeSyntaxMaterializationResponse,
    manifest_path: &std::path::Path,
    dry_plan: bool,
) -> serde_json::Value {
    if dry_plan {
        plan_materialization_payload(response, &request.mode, manifest_path)
    } else {
        serde_json::to_value(response).unwrap_or_else(|_| json!({}))
    }
}
