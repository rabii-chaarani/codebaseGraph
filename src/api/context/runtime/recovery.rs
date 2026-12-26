pub(super) fn status(
    store: &crate::storage::managed::ManagedStore,
) -> Result<(bool, usize), String> {
    let recovery = store
        .recover_for_read()
        .map_err(|error| error.to_string())?;
    let cleanup_pending = recovery.janitor.pending || !recovery.recovery.observation_complete;
    let cleanup = recovery.janitor.legacy;
    let pending_runs = cleanup.run_recovery.skipped_locked;
    Ok((
        cleanup_pending || cleanup.retired_generations_pending > 0 || pending_runs > 0,
        pending_runs,
    ))
}
