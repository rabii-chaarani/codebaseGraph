use super::*;
pub(super) fn run(
    worker_dispatcher: Arc<ExecutionDispatcher>,
    worker_state: CoordinatorState,
    worker_execute: Arc<Execute>,
) {
    while let Some((job, permit)) = worker_dispatcher.take() {
        let reply = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _scope = super::super::dispatch::shared_read(&job.operation_id)
                .then(|| crate::api::graph_read::session::enter(worker_dispatcher.pool.clone()));
            execute(&job, &worker_state, worker_execute.as_ref())
        }))
        .unwrap_or(None);
        drop(permit);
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
    let _budget = if crate::api::graph_read::session::coordinated() {
        if matches!(job.stream.peek(&mut [0]), Ok(0)) {
            return None;
        }
        Some(crate::api::graph_read::session::watch::install(
            job.context.deadline,
            job.stream.try_clone().ok()?,
        ))
    } else {
        None
    };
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
