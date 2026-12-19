use super::*;
pub(in crate::coordinator) fn handle_connection_dispatch(
    stream: &mut TcpStream,
    accepted_at: Instant,
    state: &CoordinatorState,
    dispatcher: &ExecutionDispatcher,
    connection: ConnectionPermit,
    prepare: Arc<Prepare>,
) {
    let admitted = request::receive(stream, accepted_at, state)
        .and_then(|req| request::prepare(req, accepted_at, prepare.as_ref()));
    let prepared = match admitted {
        Ok(prepared) => prepared,
        Err(reply) => {
            respond(stream, reply);
            return;
        }
    };
    let Ok(job_stream) = stream.try_clone() else {
        return;
    };
    let job = job(prepared, job_stream, connection);
    if let Err(job) = dispatcher.try_submit(job) {
        respond(stream, busy());
        drop(job);
    }
}
fn respond(stream: &mut TcpStream, reply: CoordinatorReply) {
    let _ = write_frame_until(stream, &reply, Instant::now() + COORDINATOR_FRAME_TIMEOUT);
}
pub(in crate::coordinator) fn busy() -> CoordinatorReply {
    CoordinatorReply::Failure(
        ApiError::new(
            "graph_busy",
            "repository graph executor is already handling another operation",
        )
        .retryable(true),
    )
}
fn job(
    prepared: request::Prepared,
    stream: TcpStream,
    _connection: ConnectionPermit,
) -> ExecutionJob {
    let request::Prepared {
        operation_id,
        invocation,
        context,
        legacy_confirmation,
    } = prepared;
    ExecutionJob {
        operation_id,
        invocation,
        context,
        legacy_confirmation,
        stream,
        _connection,
    }
}
