use super::*;
pub(super) fn context(
    operation_id: &str,
    timeout_ms: Option<u64>,
    accepted_at: Instant,
) -> Result<ExecutionContext, ApiError> {
    if timeout_ms.is_some() && !matches!(operation_id, "health" | "search") {
        return Err(ApiError::new(
            "invalid_coordinator_deadline",
            "bounded coordinator execution is only supported for health and search",
        ));
    }
    let Some(timeout_ms) = timeout_ms else {
        return Ok(ExecutionContext::default());
    };
    if timeout_ms == 0 {
        return Err(ApiError::new(
            "invalid_coordinator_deadline",
            "coordinator timeout_ms must be greater than zero",
        ));
    }
    let timeout = Duration::from_millis(timeout_ms.min(MAX_DEADLINE_MILLIS));
    Ok(ExecutionContext::with_timeout(accepted_at, timeout))
}

pub(super) fn budget(
    id: &str,
    hook: Option<u64>,
    read: Option<u64>,
    start: Instant,
) -> Result<ExecutionContext, ApiError> {
    let Some(ms) = read else {
        return context(id, hook, start);
    };
    if hook.is_some() || ms == 0 || !super::super::dispatch::shared_read(id) {
        return Err(ApiError::new(
            "invalid_coordinator_deadline",
            "invalid graph read budget",
        ));
    }
    Ok(ExecutionContext::with_timeout(
        start,
        Duration::from_millis(ms.min(120000)),
    ))
}
