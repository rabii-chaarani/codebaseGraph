use super::RefreshRuntime;
use crate::api::refresh::state::RefreshState;
use std::sync::Arc;

impl Drop for RefreshRuntime {
    fn drop(&mut self) {
        self.stop_and_join();
    }
}

impl RefreshRuntime {
    pub(crate) fn state(&self) -> Arc<RefreshState> {
        Arc::clone(&self.state)
    }

    pub(crate) fn request_stop(&self) {
        self.state.request_stop();
    }

    pub(crate) fn stop_and_join(&mut self) {
        self.request_stop();
        if let Some(thread) = self.thread.take() {
            let joined = thread.join();
            if joined.is_err() && self.state.snapshot().backend != "failed" {
                self.state.set_error(
                    "failed",
                    "refresh supervisor thread panicked during teardown".into(),
                );
            }
            // No status/owner mutex is held across join or panic-payload disposal.
            drop(joined);
        }
    }
}
