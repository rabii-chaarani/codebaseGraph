use super::*;
impl ExecutionContext {
    pub(crate) fn remaining(self) -> Result<Option<Duration>, ApiError> {
        self.remaining_at(Instant::now())
    }
    pub(super) fn remaining_at(self, now: Instant) -> Result<Option<Duration>, ApiError> {
        self.deadline
            .map(|deadline| {
                deadline
                    .checked_duration_since(now)
                    .filter(|d| !d.is_zero())
                    .ok_or_else(Self::expired_error)
            })
            .transpose()
    }

    pub(crate) fn expired_error() -> ApiError {
        ApiError::new("deadline_exceeded", "request execution deadline expired")
    }
}
