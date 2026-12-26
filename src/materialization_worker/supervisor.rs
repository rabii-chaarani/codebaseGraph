use super::*;
pub(super) fn supervise_worker_process(
    child: &mut PreparedChild,
    should_cancel: &impl Fn() -> bool,
) -> Result<ExitOutcome, String> {
    loop {
        if should_cancel() {
            return child.terminate("cancel");
        }
        if let Some(outcome) = child.try_wait()? {
            return Ok(outcome);
        }
        thread::sleep(SUPERVISOR_CHECK_INTERVAL);
    }
}

pub(super) fn run(
    child: &mut PreparedChild,
    should_cancel: &impl Fn() -> bool,
    worker_pid: &mut impl FnMut(Option<u32>),
    pid: u32,
) -> Result<ExitOutcome, String> {
    debug_worker_start_barrier(should_cancel).and_then(|()| {
        if should_cancel() {
            child.terminate("cancel")
        } else {
            child.start().and_then(|()| {
                worker_pid(Some(pid));
                supervise_worker_process(child, should_cancel)
            })
        }
    })
}
