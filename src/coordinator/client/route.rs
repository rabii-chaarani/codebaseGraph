use super::*;
impl CoordinatorClient {
    pub(super) fn lock_route(
        &self,
        context: ExecutionContext,
    ) -> Result<MutexGuard<'_, CoordinatorRoute>, ApiError> {
        if context.deadline.is_none() {
            return self.inner.route.lock().map_err(|_| {
                ApiError::new(
                    "coordinator_unavailable",
                    "coordinator route lock is poisoned",
                )
                .retryable(true)
            });
        }
        loop {
            context.remaining()?;
            match self.inner.route.try_lock() {
                Ok(route) => return Ok(route),
                Err(std::sync::TryLockError::Poisoned(error)) => {
                    return Err(ApiError::new(
                        "coordinator_unavailable",
                        format!("coordinator route lock is poisoned: {error}"),
                    )
                    .retryable(true));
                }
                Err(std::sync::TryLockError::WouldBlock) => {
                    thread::sleep(COORDINATOR_POLL_INTERVAL);
                }
            }
        }
    }
}
