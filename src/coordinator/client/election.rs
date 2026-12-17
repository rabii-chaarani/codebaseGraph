use super::*;
impl CoordinatorClient {
    pub(super) fn refresh_route(&self) -> Result<(), String> {
        self.refresh_route_with_context(ExecutionContext::default())
            .map_err(|error| error.message)
    }

    pub(super) fn refresh_route_with_context(
        &self,
        context: ExecutionContext,
    ) -> Result<(), ApiError> {
        let election_deadline = context.deadline.map_or_else(
            || Instant::now() + ELECTION_TIMEOUT,
            |deadline| deadline.min(Instant::now() + ELECTION_TIMEOUT),
        );
        loop {
            context.remaining()?;
            if self.try_lead(context)? || self.try_follow(context)? {
                return Ok(());
            }
            if Instant::now() >= election_deadline {
                return Err(budget::timeout(context, &self.inner.control.state));
            }
            thread::sleep(
                COORDINATOR_POLL_INTERVAL
                    .min(election_deadline.saturating_duration_since(Instant::now())),
            );
        }
    }
}
