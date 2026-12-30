#[cfg(test)]
use crate::storage::maintenance::collection::budget::MemoryBox;
#[cfg(test)]
use crate::storage::maintenance::lifecycle::admission::PreparedLegacyConfirmationSource;

use super::super::DriverSnapshot;
#[cfg(test)]
use super::super::{RequestDisposition, TargetBinding, Trigger};
use super::MaintenanceHandle;

mod joined;

impl<A> MaintenanceHandle<A> {
    pub(crate) fn snapshot(&self) -> DriverSnapshot {
        self.shared.mailbox.lock().snapshot
    }

    /// Wait until the startup attempt has disposed its work. A rebind returns
    /// the new snapshot, while stop waits for terminal worker publication.
    pub(crate) fn wait_for_first_attempt(&self) -> DriverSnapshot {
        let control = self.shared.mailbox.lock();
        joined::wait(&self.shared.mailbox.wake, control, 0)
    }

    #[cfg(test)]
    pub(crate) fn request_and_wait(
        &self,
        trigger: Trigger,
        confirmation: Option<TargetBinding>,
    ) -> DriverSnapshot {
        self.request_and_wait_with_source(trigger, confirmation, None)
    }

    #[cfg(test)]
    pub(crate) fn request_and_wait_with_source(
        &self,
        trigger: Trigger,
        confirmation: Option<TargetBinding>,
        mut source: Option<MemoryBox<PreparedLegacyConfirmationSource>>,
    ) -> DriverSnapshot {
        let mut control = self.shared.mailbox.lock();
        if control.demand_gate(confirmation) != RequestDisposition::Enqueued {
            return control.snapshot;
        }
        control.enqueue(trigger, confirmation.is_some(), &mut source);
        let sequence = control.scheduler.sequence;
        self.shared.mailbox.wake.notify_all();
        joined::wait(&self.shared.mailbox.wake, control, sequence)
    }
}
