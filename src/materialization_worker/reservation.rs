use super::*;
pub(super) fn reserve(
    options: &MaterializeOptions,
    wait_for_lock: bool,
    should_cancel: &impl Fn() -> bool,
) -> Result<WorkerLease, String> {
    initialize_fresh_worker_domain(options)?;
    let lease = if wait_for_lock {
        acquire_worker_lease_cancellable(options, should_cancel)?
    } else {
        acquire_worker_lease(options)?
    };
    if should_cancel() {
        return Err(materialization_cancelled_error());
    }
    recover_orphan_worker(options, should_cancel)?;
    if should_cancel() {
        return Err(materialization_cancelled_error());
    }
    Ok(lease)
}
