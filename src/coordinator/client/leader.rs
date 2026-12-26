use super::*;
impl CoordinatorClient {
    pub(super) fn try_lead(&self, context: ExecutionContext) -> Result<bool, ApiError> {
        self.initialize_storage()?;
        if let Some(lease) = try_open_locked(&self.inner.control.lock, LockMode::Exclusive)
            .map_err(|error| {
                ApiError::new("coordinator_unavailable", error.to_string()).retryable(true)
            })?
        {
            let (state, owner) = start_owner(
                self.inner.control.clone(),
                lease,
                self.inner.api_config.clone(),
            )
            .map_err(|error| ApiError::new("coordinator_unavailable", error).retryable(true))?;
            context.remaining()?;
            let old_owner = {
                let mut route = self.lock_route(context)?;
                route.state = Some(state);
                route.owner.replace(Arc::new(owner))
            };
            drop(old_owner);
            return Ok(true);
        }
        Ok(false)
    }
}
