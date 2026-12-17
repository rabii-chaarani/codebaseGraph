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
    let worker_dispatcher = Arc::clone(dispatcher);
    let worker_state = state.clone();

    let worker_execute = Arc::clone(&execute);
    let worker = spawn_execution_worker(move || {
        worker::run(worker_dispatcher, worker_state, worker_execute)
    });
    let Ok(worker) = worker else {
        dispatcher.stop_admission();
        return;
    };
    let registry = Arc::new(ConnectionRegistry::default());
    let handlers = listener::accept(listener, state, stop, dispatcher, &registry, &prepare);
    dispatcher.stop_admission();
    registry.close_all();
    for handler in handlers {
        let _ = handler.join();
    }
    let _ = worker.join();
    registry.close_all();
    registry.join_writers();
}
