use super::*;
pub(super) fn accept(
    listener: TcpListener,
    state: &CoordinatorState,
    stop: &AtomicBool,
    dispatcher: &Arc<ExecutionDispatcher>,
    registry: &Arc<ConnectionRegistry>,
    prepare: &Arc<Prepare>,
) -> Vec<JoinHandle<()>> {
    let mut handlers = Vec::new();
    while !stop.load(Ordering::Acquire) {
        dispatcher.expire();
        let Ok((stream, _)) = listener.accept() else {
            thread::sleep(COORDINATOR_POLL_INTERVAL);
            continue;
        };
        if let Some(handler) = spawn(stream, state, dispatcher, registry, prepare) {
            handlers.push(handler);
        }
        reap(&mut handlers);
    }
    handlers
}
fn spawn(
    mut stream: TcpStream,
    state: &CoordinatorState,
    dispatcher: &Arc<ExecutionDispatcher>,
    registry: &Arc<ConnectionRegistry>,
    prepare: &Arc<Prepare>,
) -> Option<JoinHandle<()>> {
    let accepted_at = Instant::now();
    stream.set_nonblocking(true).ok()?;
    let Ok(connection) = registry.register(&stream) else {
        let _ = stream.shutdown(std::net::Shutdown::Both);
        return None;
    };
    let server_state = state.clone();
    let server_dispatcher = Arc::clone(dispatcher);
    let server_prepare = Arc::clone(prepare);
    thread::Builder::new()
        .name("codebase-graph-coordinator-client".to_string())
        .spawn(move || {
            handle_connection_dispatch(
                &mut stream,
                accepted_at,
                &server_state,
                &server_dispatcher,
                connection,
                server_prepare,
            );
        })
        .ok()
}
fn reap(handlers: &mut Vec<JoinHandle<()>>) {
    let mut index = 0;
    while index < handlers.len() {
        if handlers[index].is_finished() {
            let handler = handlers.swap_remove(index);
            let _ = handler.join();
        } else {
            index += 1;
        }
    }
}
