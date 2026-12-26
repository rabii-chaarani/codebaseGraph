use super::*;
pub(super) fn wait(
    context: ExecutionContext,
    deadline: Instant,
    reply: &CoordinatorReply,
) -> Result<(), ApiError> {
    check_deadline(
        context,
        deadline,
        reply,
        "repository coordinator kept rejecting the request before dispatch",
    )?;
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
    check_deadline(
        context,
        deadline,
        reply,
        "repository coordinator route stayed stale",
    )?;
    if context.deadline.is_some() {
        return Err(ApiError::new(
                            "coordinator_route_stale",
                            "repository coordinator rejected the request; route recovery continues in the background",
                        )
                        .retryable(true));
    }
    Ok(())
}

fn check_deadline(
    context: ExecutionContext,
    deadline: Instant,
    reply: &CoordinatorReply,
    reason: &str,
) -> Result<(), ApiError> {
    if Instant::now() < deadline {
        return Ok(());
    }
    if context.deadline.is_some() {
        return Err(ExecutionContext::expired_error());
    }
    Err(ApiError::new("coordinator_unavailable", format!("{reason}: {reply:?}")).retryable(true))
}
