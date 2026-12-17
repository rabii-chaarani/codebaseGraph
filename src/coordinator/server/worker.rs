use super::*;
pub(super) fn run(
    worker_dispatcher: Arc<ExecutionDispatcher>,
    worker_state: CoordinatorState,
    worker_execute: Arc<Execute>,
) {
    while let Some(job) = worker_dispatcher.take() {
        let reply = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            execute(&job, &worker_state, worker_execute.as_ref())
        }))
        .unwrap_or(None);
        worker_dispatcher.finish_one();
        if let Some(reply) = reply {
            let registry = Arc::clone(&job._connection.registry);
            registry.send_response(job.stream, reply, job._connection);
        } else {
            let _ = job.stream.shutdown(std::net::Shutdown::Both);
            drop(job._connection);
        }
    }
}
fn execute(
    job: &ExecutionJob,
    state: &CoordinatorState,
    worker_execute: &Execute,
) -> Option<CoordinatorReply> {
    job.context.remaining().ok()?;
    let result = worker_execute(
        &job.operation_id,
        &job.invocation,
        job.context,
        job.legacy_confirmation,
    );
    job.context.remaining().ok()?;
    match result {
        Ok(mut response) => {
            status::attach_coordinator_status(&mut response, state);
            Some(CoordinatorReply::Success(response))
        }
        Err(error) => Some(CoordinatorReply::Failure(error)),
    }
}
