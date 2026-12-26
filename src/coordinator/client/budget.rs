use super::*;
pub(super) fn timeout(context: ExecutionContext, path: &std::path::Path) -> ApiError {
    if context.remaining().is_err() {
        return ExecutionContext::expired_error();
    }
    ApiError::new(
        "coordinator_unavailable",
        format!(
            "timed out waiting for repository coordinator at {}",
            path.display()
        ),
    )
    .retryable(true)
}
