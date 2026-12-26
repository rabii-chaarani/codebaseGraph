use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, MaterializationRequest, OperationResponse};
use crate::api::materialization::MaterializeOptions;
use serde_json::json;
mod execute;
pub(super) use execute::*;
mod isolated;
pub(super) use isolated::*;
mod response;
use response::*;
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
#[cfg(test)]
#[test]
fn worker_error_retains_message() {
    let e = response::materialization_api_error("problem".into());
    assert_eq!(e.code, "materialization_failed");
    assert_eq!(e.message, "problem");
}
