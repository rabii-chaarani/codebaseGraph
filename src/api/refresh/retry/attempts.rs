use super::{RefreshAttempt, RefreshRetryPolicy};
use std::thread;

pub(super) fn retry_refresh(
    policy: RefreshRetryPolicy,
    max_attempts: Option<usize>,
    mut attempt: impl FnMut() -> Result<RefreshAttempt, String>,
) -> Result<bool, String> {
    let mut delay = policy.initial_delay;
    let mut attempts = 0_usize;
    loop {
        attempts = attempts.saturating_add(1);
        match attempt()? {
            RefreshAttempt::Complete(result) => return Ok(result),
            RefreshAttempt::Retry if max_attempts.is_some_and(|max| attempts >= max.max(1)) => {
                return Ok(false)
            }
            RefreshAttempt::Retry => thread::sleep(policy.take_delay(&mut delay)),
        }
    }
}
