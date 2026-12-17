use super::*;
use std::sync::atomic::Ordering;
impl Drop for CoordinatorOwner {
    fn drop(&mut self) {
        self.stop_and_drain();
    }
}
impl CoordinatorOwner {
    pub(in crate::coordinator) fn is_running(&self) -> bool {
        self.thread.is_running()
    }
    pub(in crate::coordinator) fn stop_and_drain(&self) {
        self.stop.store(true, Ordering::Release);
        self.refresh_cancel.request_stop();
        self.dispatcher.stop_admission();
        assert!(
            self.thread.join(),
            "coordinator owner cannot drain its own serving thread"
        );
    }
}
