use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, MaterializationRequest, OperationResponse};
use crate::api::materialization::{
    build_request, execute_materialization_request, plan_materialization_payload, read_request,
    MaterializeOptions,
};
use crate::api::refresh::RefreshState;
use crate::error::NativeError;
use crate::materialization_worker::execute_explicit_worker;
use crate::protocol::{NativeSyntaxMaterializationRequest, NativeSyntaxMaterializationResponse};
use serde_json::json;

pub(super) fn execute_materialization(
    request: &MaterializationRequest,
    runtime: &RepoRuntime,
    dry_plan: bool,
) -> Result<OperationResponse, ApiError> {
    if !dry_plan {
        reject_legacy_write_operation(runtime)?;
    }
    let materialize_options = MaterializeOptions::from_request(request, runtime, dry_plan);

    let mut native_request = if let Some(request_path) = request.native_request_path.as_ref() {
        read_request(request_path)
            .map_err(|error| ApiError::new("materialization_request_failed", error))?
    } else {
        build_request(&materialize_options)
            .map_err(|error| ApiError::new("materialization_build_failed", error))?
    };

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

pub(super) fn execute_isolated_materialization(
    request: &MaterializationRequest,
    runtime: &RepoRuntime,
    refresh: Option<&RefreshState>,
) -> Result<OperationResponse, ApiError> {
    reject_legacy_write_operation(runtime)?;
    let options = MaterializeOptions::from_request(request, runtime, false);
    let response = execute_explicit_worker(&options, |pid| {
        if let Some(refresh) = refresh {
            refresh.set_worker_pid(pid);
        }
    })
    .map_err(materialization_api_error)?;
    Ok(materialization_operation_response(
        request, runtime, &response, false,
    ))
}

fn materialization_operation_response(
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

fn materialization_api_error(message: String) -> ApiError {
    ApiError::new("materialization_failed", message)
}

fn execute_plan_native(
    request: &NativeSyntaxMaterializationRequest,
) -> Result<NativeSyntaxMaterializationResponse, NativeError> {
    crate::plan_materialization(request)
}

pub(super) fn reject_legacy_write_operation(runtime: &RepoRuntime) -> Result<(), ApiError> {
    runtime.require_graph_write().map_err(|message| {
        let remediation = runtime
            .remediation()
            .unwrap_or_else(|| "Run `codebase-graph reinstall`.".to_string());
        ApiError::new("legacy_storage_requires_reinstall", message)
            .with_details(json!({
                "schema_version": runtime.legacy_schema_version().unwrap_or(1),
                "remediation": remediation,
            }))
            .retryable(false)
    })
}

fn materialization_payload(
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
