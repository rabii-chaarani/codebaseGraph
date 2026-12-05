use std::sync::Arc;

use super::super::DriverLiveness;
use super::{MaintenanceHandle, SourceCapture};

impl<A> Drop for SourceCapture<A> {
    fn drop(&mut self) {
        self.shared.mailbox.lock().capturing_source = false;
        self.shared.mailbox.wake.notify_all();
    }
}
impl<A> MaintenanceHandle<A> {
    pub(crate) fn begin_source_capture(&self) -> Option<SourceCapture<A>> {
        let previous = {
            let mut control = self.shared.mailbox.lock();
            if control.stopping
                || control.snapshot.liveness == DriverLiveness::Failed
                || control.snapshot.running
                || control.source_payloads_parked
                || control.claimed_source.is_some()
                || control.capturing_source
            {
                return None;
            }
            control.capturing_source = true;
            control.confirmation = false;
            control.confirmation_source.take()
        };
        // This request owns no execution authority. Old pins are gone BEFORE
        // the replacement request opens its source pair.
        drop(previous);
        Some(SourceCapture {
            shared: Arc::clone(&self.shared),
        })
    }
}
