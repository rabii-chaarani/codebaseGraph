use super::*;

pub(super) fn acquire_worker_lease_cancellable(
    options: &MaterializeOptions,
    should_cancel: &impl Fn() -> bool,
) -> Result<WorkerLease, String> {
    let lock_path = worker_control_paths(options)?.0;
    loop {
        if should_cancel() {
            return Err(materialization_cancelled_error());
        }
        match try_open_locked(&lock_path, LockMode::Exclusive)
            .map_err(|error| format!("failed to acquire materialization worker lock: {error}"))?
        {
            Some(lease) => {
                if should_cancel() {
                    drop(lease);
                    return Err(materialization_cancelled_error());
                }
                return Ok(lease);
            }
            None => thread::sleep(SUPERVISOR_CHECK_INTERVAL),
        }
    }
}
