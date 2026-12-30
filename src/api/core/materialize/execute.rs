use super::*;
use crate::api::materialization::{build_request, execute_materialization_request, read_request};
use crate::error::NativeError;
use crate::protocol::{NativeSyntaxMaterializationRequest, NativeSyntaxMaterializationResponse};
pub(in crate::api::core) fn execute_materialization(
    request: &MaterializationRequest,
    runtime: &RepoRuntime,
    dry_plan: bool,
) -> Result<OperationResponse, ApiError> {
    if !dry_plan {
        reject_legacy_write_operation(runtime)?;
    }
    let materialize_options = MaterializeOptions::from_request(request, runtime, dry_plan);
    let mut native_request = load(request, &materialize_options)?;
    let response = if dry_plan {
        native_request.atomic_rebuild = false;
        execute_plan_native(&native_request)
            .map_err(|error| ApiError::new("materialization_plan_failed", error.to_string()))?
    } else {
        execute_materialization_request(&materialize_options, native_request)
            .map(|(_, response)| response)
            .map_err(materialization_api_error)?
    };

    Ok(materialization_operation_response(
        request, runtime, &response, dry_plan,
    ))
}
fn load(
    request: &MaterializationRequest,
    materialize_options: &MaterializeOptions,
) -> Result<NativeSyntaxMaterializationRequest, ApiError> {
    if let Some(request_path) = request.native_request_path.as_ref() {
        read_request(request_path)
            .map_err(|error| ApiError::new("materialization_request_failed", error))
    } else {
        build_request(materialize_options)
            .map_err(|error| ApiError::new("materialization_build_failed", error))
    }
}
fn execute_plan_native(
    request: &NativeSyntaxMaterializationRequest,
) -> Result<NativeSyntaxMaterializationResponse, NativeError> {
    if crate::api::syntax_v6() {
        return crate::api::materialization::syntax_plan(request);
    }
    crate::plan_materialization(request)
}
