use super::super::{DriverLiveness, MaintenanceAdmission, MaintenanceHandle};
use super::MaintenanceRuntime;

impl<A: MaintenanceAdmission> MaintenanceRuntime<A> {
    #[cfg(test)]
    pub(in crate::storage::maintenance::collection::scheduler) fn worker_is_finished(
        &self,
    ) -> bool {
        self.thread
            .as_ref()
            .expect("test worker has a join handle")
            .is_finished()
    }

    pub(crate) fn handle(&self) -> MaintenanceHandle<A> {
        self.handle.clone()
    }

    pub(crate) fn request_stop(&self) {
        // Dispatcher lock order never overlaps the mailbox. Stop winning either
        // actual admission or the later mailbox gate prevents new storage work.
        self.handle.shared.admission.stop_admission();
        let mut control = self.handle.shared.mailbox.lock();
        control.stopping = true;
        control.confirmation = false;
        control.confirmation_source = None;
        if control.snapshot.liveness == DriverLiveness::Running {
            control.snapshot.liveness = DriverLiveness::Stopping;
        }
        self.handle.shared.mailbox.wake.notify_all();
    }

    pub(crate) fn stop_and_join(&mut self) {
        self.request_stop();
        // No shared mutex (including a join-handle mutex) is held while joining.
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
impl<A: MaintenanceAdmission> Drop for MaintenanceRuntime<A> {
    fn drop(&mut self) {
        self.stop_and_join();
    }
}
