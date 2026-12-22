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

type Outcome = Result<
    (
        NativeSyntaxMaterializationRequest,
        NativeSyntaxMaterializationResponse,
    ),
    String,
>;
mod bind;
mod dispatch;
mod pipeline;
mod refresh;
mod space;
pub(crate) use dispatch::execute_materialization_request;
pub(super) use refresh::{acknowledge_refresh_noop, refresh_plan_is_current};

#[cfg(test)]
mod tests;
