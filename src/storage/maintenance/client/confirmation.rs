use crate::storage::maintenance::collection::scheduler::DriverLiveness;
#[cfg(test)]
use {
    crate::storage::maintenance::collection::scheduler::RequestDisposition,
    crate::storage::maintenance::collection::scheduler::Trigger,
};

use super::MaintenanceClient;

#[cfg(test)]
mod direct;

impl<A> MaintenanceClient<A> {
    pub(crate) fn wait_for_first_attempt(&self) {
        loop {
            let snapshot = self.handle.wait_for_first_attempt();
            if matches!(
                snapshot.liveness,
                DriverLiveness::Stopped | DriverLiveness::Failed
            ) || snapshot.last_attempt.is_some_and(|attempt| {
                attempt.binding == snapshot.binding && attempt.generation == snapshot.generation
            }) {
                return;
            }
            // Initial legacy witness acquisition changes the placeholder
            // binding. That preparation-only handoff is not the transient
            // owner's promised advisory pass for the now-bound destination.
        }
    }

    #[cfg(test)]
    pub(crate) fn confirm_and_wait(&self) -> bool {
        // A placeholder-generation handoff is not the bound target's startup
        // pass. It must finish before this request can reserve source pins.
        self.wait_for_first_attempt();
        if !self.target.accepts_legacy_confirmation() {
            return self.request_direct_and_wait();
        }
        let Some(binding) = self.observer.snapshot().binding else {
            return false;
        };
        if self.request_confirmation(Trigger::Health, binding) != RequestDisposition::Enqueued {
            return false;
        }
        let snapshot = self.handle.request_and_wait(Trigger::Health, None);
        snapshot.binding == binding && !matches!(snapshot.liveness, DriverLiveness::Failed)
    }
}
