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
    selector: RepoSelector,
    deadline: Instant,
) -> Result<CoordinatorCodebaseGraphApi, String> {
    let mut attempts = 0;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err("agent hook graph lookup exceeded its deadline".to_string());
        }
        match CoordinatorCodebaseGraphApi::connect(selector.clone(), None) {
            Ok(session) => return Ok(session),
            Err(error) if attempts == 0 && retryable(&error) => attempts += 1,
            Err(error) => return Err(error),
        }
    }
}

mod call;
pub(super) use call::call_session_with_budget;
