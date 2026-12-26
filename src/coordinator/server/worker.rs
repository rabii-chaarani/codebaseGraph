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
            execution::execute(
                &job,
                &worker_dispatcher,
                &worker_state,
                worker_execute.as_ref(),
            )
        }))
        .unwrap_or(None);
        execution::record(&job, &worker_dispatcher);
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
mod execution;
mod execution_scope;
