use super::*;
pub(super) fn wait(
    context: ExecutionContext,
    deadline: Instant,
    reply: &CoordinatorReply,
) -> Result<(), ApiError> {
    if Instant::now() >= deadline {
        return Err(if context.deadline.is_some() {
            ExecutionContext::expired_error()
        } else {
            ApiError::new(
                "coordinator_unavailable",
                format!(
                    "repository coordinator kept rejecting the request before dispatch: {reply:?}"
                ),
            )
            .retryable(true)
        });
    }
    thread::sleep(
        COORDINATOR_POLL_INTERVAL.min(deadline.saturating_duration_since(Instant::now())),
    );
    Ok(())
}
pub(super) fn check_stale(
    context: ExecutionContext,
    deadline: Instant,
    reply: &CoordinatorReply,
) -> Result<(), ApiError> {
    if Instant::now() >= deadline {
        return Err(if context.deadline.is_some() {
            ExecutionContext::expired_error()
        } else {
            ApiError::new(
                "coordinator_unavailable",
                format!("repository coordinator route stayed stale: {reply:?}"),
            )
            .retryable(true)
        });
    }
    if context.deadline.is_some() {
        return Err(ApiError::new(
                            "coordinator_route_stale",
                            "repository coordinator rejected the request; route recovery continues in the background",
                        )
                        .retryable(true));
    }
    Ok(())
}
