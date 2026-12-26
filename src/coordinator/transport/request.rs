use super::*;
pub(in crate::coordinator) fn send_to_state(
    state: &CoordinatorState,
    command: &CoordinatorCommand,
    context: ExecutionContext,
) -> Result<CoordinatorReply, ApiError> {
    validate_state(state).map_err(|error| ApiError::new("coordinator_protocol_error", error))?;
    context.remaining()?;
    let ping = matches!(command, CoordinatorCommand::Ping);
    let mut stream = connect::open(state, &context, ping)?;
    let (timeout_ms, execution_deadline) = budget::deadlines(context)?;
    let request = CoordinatorRequest {
        version: COORDINATOR_PROTOCOL_VERSION,
        token: state.token.clone(),
        timeout_ms: timeout_ms.filter(|_| !context.extended),
        read_budget_ms: timeout_ms.filter(|_| context.extended && state.supports_read_budget),
        command: command.clone(),
    };
    exchange(&mut stream, &request, execution_deadline, ping)
}
fn exchange(
    stream: &mut TcpStream,
    request: &CoordinatorRequest,
    execution_deadline: Option<Instant>,
    ping: bool,
) -> Result<CoordinatorReply, ApiError> {
    let on_error = |error| {
        if execution_deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            ExecutionContext::expired_error()
        } else {
            ApiError::new("coordinator_transport_error", error).retryable(ping)
        }
    };
    let write_deadline = execution_deadline
        .unwrap_or_else(|| Instant::now() + COORDINATOR_FRAME_TIMEOUT)
        .min(Instant::now() + COORDINATOR_FRAME_TIMEOUT);
    write_frame_until(stream, request, write_deadline).map_err(on_error)?;
    let read_deadline =
        execution_deadline.or_else(|| ping.then_some(Instant::now() + STREAM_IO_TIMEOUT));
    read::read_frame_with_policy(stream, read_deadline).map_err(on_error)
}
mod budget;
