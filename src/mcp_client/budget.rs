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
