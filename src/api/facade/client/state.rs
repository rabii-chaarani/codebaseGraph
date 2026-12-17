use super::*;
impl CoordinatorCodebaseGraphApi {
    /// Returns the process-local coordinator executor state when this facade owns it.
    pub(crate) fn active_operation(&self) -> Option<bool> {
        self.client.active_operation()
    }

    pub(crate) fn drain_owned_operation(&self) {
        self.client.drain_owned_operation();
    }
}
