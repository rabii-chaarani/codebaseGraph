use super::*;
pub(super) fn retryable(error: &str) -> bool {
    let lower = error.to_ascii_lowercase();
    [
        "connect",
        "timed out",
        "timeout",
        "refused",
        "not running",
        "startup",
    ]
    .iter()
    .any(|term| lower.contains(term))
}

pub(super) fn open_session_with_budget(
    endpoint: &str,
    fingerprint: &str,
    deadline: Instant,
) -> Result<McpLoopbackSession, String> {
    let mut attempts = 0;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err("agent hook graph lookup exceeded its deadline".to_string());
        }
        match McpLoopbackSession::connect(
            endpoint,
            Some(fingerprint),
            remaining.min(MAX_HOOK_TIMEOUT),
        ) {
            Ok(session) => return Ok(session),
            Err(error) if attempts == 0 && retryable(&error) => attempts += 1,
            Err(error) => return Err(error),
        }
    }
}

pub(super) fn call_session_with_budget(
    session: &McpLoopbackSession,
    repo_root: &Path,
    name: &str,
    arguments: Value,
    deadline: Instant,
) -> Result<Value, String> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err("agent hook graph lookup exceeded its deadline".to_string());
    }
    session.call_tool_with_deadline(
        name,
        arguments,
        Some(repo_root),
        remaining.min(MAX_HOOK_TIMEOUT),
        deadline,
    )
}
