use super::*;
pub(super) fn observe(inner: &Arc<ClientInner>) {
    let (state, owner) = inner
        .route
        .lock()
        .ok()
        .map(|route| (route.state.clone(), route.owner.clone()))
        .unwrap_or((None, None));
    let reachable = match owner {
        Some(owner) => owner.is_running(),
        None => state
            .as_ref()
            .is_some_and(|state| ping_state(state).is_ok()),
    };
    if !reachable {
        let client = CoordinatorClient {
            inner: Arc::clone(inner),
        };
        let _ = client.refresh_route();
    }
}
