use super::*;
impl CoordinatorClient {
    pub(super) fn try_follow(&self, context: ExecutionContext) -> Result<bool, ApiError> {
        let Ok(state) = read_coordinator_state(&self.inner.control.state) else {
            return Ok(false);
        };
        if ping_state_with_context(&state, context).is_err() {
            return Ok(false);
        }
        let mut route = self.lock_route(context)?;
        let same_endpoint = route
            .state
            .as_ref()
            .is_some_and(|current| current.endpoint == state.endpoint);
        let old_owner = if same_endpoint {
            None
        } else {
            route.owner.take()
        };
        route.state = Some(state);
        drop(route);
        drop(old_owner);
        Ok(true)
    }
}
