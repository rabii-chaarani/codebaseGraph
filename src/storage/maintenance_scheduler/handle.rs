use std::sync::Arc;

use super::shared::Shared;

mod capture;
mod request;
mod wait;

/// Clone owns only bounded control state. It never owns Runtime, API or refresh.
pub(crate) struct MaintenanceHandle<A> {
    pub(super) shared: Arc<Shared<A>>,
}
impl<A> Clone for MaintenanceHandle<A> {
    fn clone(&self) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
        }
    }
}

/// A fixed reservation prevents two request threads from opening duplicate
/// source pins. The worker cannot begin another preparation until it is dropped.
pub(crate) struct SourceCapture<A> {
    shared: Arc<Shared<A>>,
}
