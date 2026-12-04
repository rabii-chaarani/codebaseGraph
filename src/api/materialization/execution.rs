use super::options::{
    capture_materialization_identity, validate_configured_storage_root,
    validate_native_request_identity, MaterializationIntent, MaterializeOptions,
};
use super::publication::finalize_materialization;
use super::request::{build_request, read_request};
use super::storage::{prepare_storage_execution, StorageExecution};
use crate::api::context::RepositoryIdentity;
use crate::protocol::{
    NativeSyntaxMaterializationRequest, NativeSyntaxMaterializationResponse,
    MATERIALIZATION_MANIFEST_SCHEMA_VERSION,
};
use std::time::Instant;

pub(crate) fn execute_materialization(
    options: &MaterializeOptions,
) -> Result<
    (
        NativeSyntaxMaterializationRequest,
        NativeSyntaxMaterializationResponse,
    ),
    String,
> {
    let request = match options.native_request.as_ref() {
        Some(request_path) => read_request(request_path)?,
        None => build_request(options)?,
    };
    execute_materialization_request(options, request)
}

pub(crate) fn execute_candidate_materialization(
    options: &MaterializeOptions,
    candidate_paths: Vec<String>,
) -> Result<
    (
        NativeSyntaxMaterializationRequest,
        NativeSyntaxMaterializationResponse,
    ),
    String,
> {
    let mut request = build_request(options)?;
    request.candidate_paths = candidate_paths;
    execute_materialization_request(options, request)
}

pub(crate) fn execute_materialization_request(
    options: &MaterializeOptions,
    request: NativeSyntaxMaterializationRequest,
) -> Result<
    (
        NativeSyntaxMaterializationRequest,
        NativeSyntaxMaterializationResponse,
    ),
    String,
> {
    let identity = capture_materialization_identity(options)?;
    validate_native_request_identity(identity.as_ref(), &request.source_root)?;
    validate_configured_storage_root(options, identity.as_ref())?;

    let mut request = request;
    let execution = prepare_storage_execution(options)?;
    request.db_path = execution.request_db_path().to_string_lossy().into_owned();
    request.staging_dir = execution.staging_root().to_string_lossy().into_owned();
    request.previous_manifest = execution.previous_manifest().clone();
    request.artifact_root = execution.artifact_root().to_string_lossy().into_owned();
    request.manifest_schema_version = MATERIALIZATION_MANIFEST_SCHEMA_VERSION;
    if let Some(identity) = identity.as_ref() {
        if let Err(error) = identity.validate() {
            return Err(execution.abort_with_cleanup(format!(
                "materialization repository identity changed before execution: {error}"
            )));
        }
    }
    if options.intent == MaterializationIntent::Refresh {
        let mut response = match crate::plan_materialization(&request) {
            Ok(response) => response,
            Err(error) => return Err(execution.abort_with_cleanup(error.to_string())),
        };
        if refresh_plan_is_current(&response) {
            acknowledge_refresh_noop(execution, identity.as_ref(), &mut response)?;
            return Ok((request, response));
        }
    }
    let started = Instant::now();
    let final_request = request;
    let mut response = match crate::db_writer::with_phase_workspace_scope(
        execution.phase_workspace_root(),
        execution.phase_owner_scope(),
        || crate::execute_materialization_pipeline(&final_request),
    ) {
        Ok(response) => response,
        Err(error) => return Err(execution.abort_with_cleanup(error.to_string())),
    };
    response.phase_timings.insert(
        "native_cli_seconds".to_string(),
        started.elapsed().as_secs_f64(),
    );
    finalize_materialization(execution, &final_request, &mut response, identity.as_ref())?;
    Ok((final_request, response))
}

pub(super) fn acknowledge_refresh_noop(
    execution: StorageExecution,
    identity: Option<&RepositoryIdentity>,
    response: &mut NativeSyntaxMaterializationResponse,
) -> Result<(), String> {
    if let Some(identity) = identity {
        if let Err(error) = identity.validate() {
            return Err(execution.abort_with_cleanup(format!(
                "materialization repository identity changed before refresh acknowledgement: {error}"
            )));
        }
    }
    response.storage_format = execution.storage_format().to_string();
    response.active_generation = execution.active_generation();
    execution.finish_without_publish()
}

fn refresh_plan_is_current(response: &NativeSyntaxMaterializationResponse) -> bool {
    !response.diff.force_rebuild
        && response.diff.added.is_empty()
        && response.diff.modified.is_empty()
        && response.diff.deleted.is_empty()
}
