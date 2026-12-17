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
    let (timeout_ms, execution_deadline) = deadlines(context)?;
    let request = CoordinatorRequest {
        version: COORDINATOR_PROTOCOL_VERSION,
        token: state.token.clone(),
        timeout_ms,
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
fn deadlines(context: ExecutionContext) -> Result<(Option<u64>, Option<Instant>), ApiError> {
    let timeout_ms = context
        .remaining()?
        .map(|remaining| remaining.as_nanos().saturating_add(999_999) / 1_000_000)
        .map(|millis| millis.clamp(1, u128::from(MAX_DEADLINE_MILLIS)) as u64);
    let coordinator_deadline =
        timeout_ms.map(|timeout| Instant::now() + Duration::from_millis(timeout));
    let execution_deadline = context
        .deadline
        .into_iter()
        .chain(coordinator_deadline)
        .min();
    Ok((timeout_ms, execution_deadline))
}
