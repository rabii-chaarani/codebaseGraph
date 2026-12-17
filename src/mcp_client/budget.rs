use super::*;
pub(super) fn deadline(
    timeout: Duration,
    hook_deadline: Option<Instant>,
) -> Result<Instant, String> {
    let started = Instant::now();
    let request_deadline = started
        .checked_add(timeout)
        .ok_or_else(|| "managed MCP request timeout is out of range".to_string())?;
    let io_deadline = hook_deadline
        .map(|deadline| deadline.min(request_deadline))
        .unwrap_or(request_deadline);
    Ok(io_deadline)
}
pub(super) fn remaining_until(deadline: Instant, operation: &str) -> Result<Duration, String> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(format!("{operation} exceeded its deadline"));
    }
    Ok(remaining)
}

pub(super) fn hook_timeout_header_value(
    hook_deadline: Instant,
    io_deadline: Instant,
) -> Result<String, String> {
    let hook_remaining = hook_deadline.saturating_duration_since(Instant::now());
    let io_remaining = io_deadline.saturating_duration_since(Instant::now());
    let remaining = hook_remaining.min(io_remaining).min(MAX_HOOK_TIMEOUT);
    let millis = remaining.as_millis();
    if millis == 0 {
        return Err("managed MCP tool call exceeded its deadline".to_string());
    }
    Ok(millis.to_string())
}

pub(super) fn format_io_error(operation: &str, error: std::io::Error) -> String {
    if matches!(
        error.kind(),
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
    ) {
        format!("{operation}: managed MCP request exceeded its deadline")
    } else {
        format!("{operation}: {error}")
    }
}
