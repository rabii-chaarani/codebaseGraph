use super::*;
pub(super) fn direct(response: &mut NativeSyntaxMaterializationResponse, issue: Option<String>) {
    defer_artifact_maintenance(response);
    response.storage_format = "direct".to_string();
    response.active_generation = None;
    response.cleanup_pending = false;
    response.pending_runs = 0;
    if let Some(error) = issue {
        response.cleanup_pending = true;
        record_postpublication_cleanup_error(response, "direct_active_attestation_pending", error);
    }
}
pub(super) fn dispose(workspace: RunWorkspace, response: &mut NativeSyntaxMaterializationResponse) {
    // Publication, its journal transition and required readback have
    // succeeded. Failure to dispose the published run is independent.
    #[cfg(test)]
    POST_DIRECT_CLEANUP_HOOK.with(|hook| {
        if let Some(hook) = hook.take() {
            hook(workspace.root());
        }
    });
    if let Err(error) = workspace.finish() {
        response.cleanup_pending = true;
        response.pending_runs = 1;
        record_postpublication_cleanup_error(
            response,
            "direct_run_cleanup_pending",
            format!("failed to clean direct run workspace: {error}"),
        );
    }
}
