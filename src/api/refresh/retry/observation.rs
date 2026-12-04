use super::{RefreshAttempt, RefreshObserver};
use crate::api::lifecycle::is_retryable_refresh_failure;
use crate::protocol::NativeSyntaxMaterializationResponse;

pub(super) fn report_attempt(
    observer: &mut impl RefreshObserver,
    outcome: Result<NativeSyntaxMaterializationResponse, String>,
    event_count: usize,
    changed_paths: usize,
) -> Result<RefreshAttempt, String> {
    match outcome {
        Ok(response) => {
            observer.on_success(&response, event_count, changed_paths)?;
            Ok(RefreshAttempt::Complete(true))
        }
        Err(error) => {
            let retrying = is_retryable_refresh_failure(&error);
            observer.on_error(&error, retrying, event_count, changed_paths)?;
            Ok(if retrying {
                RefreshAttempt::Retry
            } else {
                RefreshAttempt::Complete(false)
            })
        }
    }
}
