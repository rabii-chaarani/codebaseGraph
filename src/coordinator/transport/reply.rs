use super::*;
pub(in crate::coordinator) fn ping_state(state: &CoordinatorState) -> Result<(), String> {
    ping_state_with_context(state, ExecutionContext::default())
}

pub(in crate::coordinator) fn ping_state_with_context(
    state: &CoordinatorState,
    context: ExecutionContext,
) -> Result<(), String> {
    match send_to_state(state, &CoordinatorCommand::Ping, context).map_err(|error| error.message)? {
        CoordinatorReply::Pong => Ok(()),
        _ => Err("repository coordinator did not answer ping".to_string()),
    }
}

pub(in crate::coordinator) fn reply_requires_route_refresh(reply: &CoordinatorReply) -> bool {
    matches!(
        reply,
        CoordinatorReply::Failure(error) if error.code == COORDINATOR_AUTHENTICATION_FAILED
    )
}

pub(in crate::coordinator) fn reply_is_safe_to_retry(reply: &CoordinatorReply) -> bool {
    matches!(
        reply,
        CoordinatorReply::Failure(error)
            if error.code == COORDINATOR_REQUEST_RECEIVE_FAILED && error.retryable
    )
}
