use super::*;
use crate::api::context::RepoRuntime;
pub(super) fn resolve(request: &OperationRequest) -> Result<Option<RepoRuntime>, ApiError> {
    let mut runtime = request
            .repo_selector()
            .map(|selector| {
                if matches!(request, OperationRequest::Materialize(materialize) if materialize.mode == "full") {
                    resolve_runtime_for_rebuild(selector)
                } else {
                    resolve_runtime(selector)
                }
            })
            .transpose()
            .map_err(|error| ApiError::new("runtime_resolution_failed", error))?;
    if let Some(value) = runtime.as_mut() {
        if operation_requires_graph_write(request) {
            ensure_writable(value)?;
        }
        if operation_may_replace_graph_state(request) {
            value.release_read_leases();
        }
    }
    Ok(runtime)
}
fn ensure_writable(runtime: &RepoRuntime) -> Result<(), ApiError> {
    runtime.require_graph_write().map_err(|message| {
        ApiError::new("legacy_storage_requires_reinstall", message)
            .with_details(serde_json::json!({
                "schema_version": 1,
                "remediation": format!(
                    "codebase-graph reinstall --repo-root {}",
                    runtime.repo_root.display()
                ),
            }))
            .retryable(false)
    })
}
