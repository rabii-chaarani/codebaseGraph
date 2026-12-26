use super::{RefreshCancellation, RefreshState};
use std::sync::atomic::Ordering;
use std::sync::Arc;

impl RefreshState {
    pub(in crate::api::refresh) fn change_callback(self: &Arc<Self>) -> impl Fn() + Send + 'static {
        let state = Arc::downgrade(self);
        move || {
            if let Some(state) = state.upgrade() {
                state.mark_dirty();
            }
        }
    }

    pub(in crate::api::refresh) fn request_stop(&self) {
        self.cancellation.request_stop();
    }

    /// Cancellation also works before startup and while Core/API clones retain state.
    pub(in crate::api::refresh) fn is_stopping(&self) -> bool {
        self.cancellation.is_stopping()
    }

    pub(in crate::api::refresh) fn request_maintenance_completion(&self) {
        let maintenance = self
            .maintenance
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone();
        if let Some(maintenance) = maintenance {
            maintenance.request(
                crate::storage::maintenance::collection::scheduler::Trigger::Completion,
                false,
            );
        }
    }
}

impl RefreshCancellation {
    pub(crate) fn request_stop(&self) {
        self.stop.store(true, Ordering::Release);
    }

    pub(super) fn is_stopping(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }
}
