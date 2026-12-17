use super::*;
pub(super) fn defer(janitor: &mut ManagedJanitorReport) {
    janitor.deferred_reason = Some("managed_recovery_deferred");
    janitor.pending = true;
    janitor.observation_complete = false;
}
pub(super) fn managed(
    response: &mut NativeSyntaxMaterializationResponse,
    published_generation: String,
    janitor: ManagedJanitorReport,
) {
    defer_artifact_maintenance(response);
    response.storage_format = "managed_v2".to_string();
    response.active_generation = Some(published_generation);
    response.cleanup_pending = janitor.pending
        || janitor.legacy.retired_generations_pending > 0
        || janitor.legacy.run_recovery.skipped_locked > 0;
    response.pending_runs = janitor.legacy.run_recovery.skipped_locked;
    record_managed_janitor_report(response, janitor);
}
