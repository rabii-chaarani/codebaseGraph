use super::*;
pub(super) fn open(
    state: &CoordinatorState,
    context: &ExecutionContext,
    ping: bool,
) -> Result<TcpStream, ApiError> {
    let connect_deadline = context.deadline.unwrap_or_else(|| {
        Instant::now()
            + if ping {
                STREAM_IO_TIMEOUT
            } else {
                CONNECT_TIMEOUT
            }
    });
    let connect_budget =
        CONNECT_TIMEOUT.min(connect_deadline.saturating_duration_since(Instant::now()));
    if connect_budget.is_zero() {
        return Err(ExecutionContext::expired_error());
    }
    let stream = TcpStream::connect_timeout(&state.endpoint, connect_budget)
        .map_err(|error| connection_error(context, error))?;
    stream.set_nonblocking(true).map_err(|error| {
        ApiError::new(
            "coordinator_unavailable",
            format!("failed to configure coordinator stream: {error}"),
        )
        .retryable(true)
    })?;
    Ok(stream)
}
fn connection_error(context: &ExecutionContext, error: std::io::Error) -> ApiError {
    if context
        .deadline
        .is_some_and(|deadline| Instant::now() >= deadline)
    {
        ExecutionContext::expired_error()
    } else {
        ApiError::new(
            "coordinator_unavailable",
            format!("failed to connect to repository coordinator: {error}"),
        )
        .retryable(true)
    }
}
