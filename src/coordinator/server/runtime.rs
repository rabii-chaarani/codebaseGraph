use super::*;
pub(in crate::coordinator) fn serve_owner_with_executor<P, E>(
    listener: TcpListener,
    state: &CoordinatorState,
    stop: &AtomicBool,
    dispatcher: &Arc<ExecutionDispatcher>,
    prepare: P,
    execute: E,
) where
    P: Fn(&str, OperationInvocation) -> Result<(OperationInvocation, Option<bool>), ApiError>
        + Send
        + Sync
        + 'static,
    E: Fn(
            &str,
            &OperationInvocation,
            ExecutionContext,
            Option<bool>,
        ) -> Result<OperationResponse, ApiError>
        + Send
        + Sync
        + 'static,
{
    let prepare = Arc::new(prepare);
    let execute = Arc::new(execute);
    serve(listener, state, stop, dispatcher, prepare, execute)
}
fn serve(
    listener: TcpListener,
    state: &CoordinatorState,
    stop: &AtomicBool,
    dispatcher: &Arc<ExecutionDispatcher>,
    prepare: Arc<Prepare>,
    execute: Arc<Execute>,
) {
    let Some(workers) = start(dispatcher, state, &execute) else {
        return;
    };
    let registry = Arc::new(ConnectionRegistry::default());
    let handlers = listener::accept(listener, state, stop, dispatcher, &registry, &prepare);
    dispatcher.stop_admission();
    registry.close_all();
    for handler in handlers {
        let _ = handler.join();
    }
    join(workers);
    registry.close_all();
    registry.join_writers();
}

fn start(
    dispatcher: &Arc<ExecutionDispatcher>,
    state: &CoordinatorState,
    execute: &Arc<Execute>,
) -> Option<Vec<JoinHandle<()>>> {
    let mut workers = Vec::new();
    for _ in 0..dispatcher.limits.max_concurrent_reads {
        let d = Arc::clone(dispatcher);
        let s = state.clone();
        let run = Arc::clone(execute);
        match spawn_execution_worker(move || worker::run(d, s, run)) {
            Ok(worker) => workers.push(worker),
            Err(_) => {
                dispatcher.stop_admission();
                join(workers);
                return None;
            }
        }
    }
    Some(workers)
}
fn join(workers: Vec<JoinHandle<()>>) {
    for worker in workers {
        let _ = worker.join();
    }
}
