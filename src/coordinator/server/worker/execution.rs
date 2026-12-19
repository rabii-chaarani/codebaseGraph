use super::*;
pub(super) fn execute(
    job: &ExecutionJob,
    dispatcher: &ExecutionDispatcher,
    state: &CoordinatorState,
    worker_execute: &Execute,
) -> Option<CoordinatorReply> {
    job.context.remaining().ok()?;
    let _budget = super::execution_scope::enter(job)?;
    let result = worker_execute(
        &job.operation_id,
        &job.invocation,
        job.context,
        job.legacy_confirmation,
    );
    job.context.remaining().ok()?;
    match result {
        Ok(mut response) => {
            status::attach_coordinator_status(&mut response, state, dispatcher);
            Some(CoordinatorReply::Success(response))
        }
        Err(error) => Some(CoordinatorReply::Failure(error)),
    }
}
pub(super) fn record(job: &ExecutionJob, worker_dispatcher: &ExecutionDispatcher) {
    if job.context.remaining().is_err() {
        worker_dispatcher.record_abort(true);
    } else if matches!(job.stream.peek(&mut [0]), Ok(0)) {
        worker_dispatcher.record_abort(false);
    }
}
