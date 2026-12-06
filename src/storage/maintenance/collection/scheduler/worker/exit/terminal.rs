use std::thread;

use super::{DriverError, DriverLiveness, WorkerExit};

impl Drop for WorkerExit<'_> {
    fn drop(&mut self) {
        let mut control = self.mailbox.lock();
        control.stopping = true;
        control.confirmation = false;
        control.confirmation_source = None;
        control.claimed_source = None;
        control.snapshot.running = false;
        if thread::panicking() {
            control.snapshot.failure = Some(DriverError::Panicked);
            control.snapshot.pending = true;
        }
        control.snapshot.liveness = if control.snapshot.failure.is_some() {
            DriverLiveness::Failed
        } else {
            DriverLiveness::Stopped
        };
        self.mailbox.wake.notify_all();
    }
}
