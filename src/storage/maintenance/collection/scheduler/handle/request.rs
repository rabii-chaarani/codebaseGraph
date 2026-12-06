use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::PreparedLegacyConfirmationSource;

use super::super::{RequestDisposition, TargetBinding, Trigger};
use super::MaintenanceHandle;

impl<A> MaintenanceHandle<A> {
    /// Confirmation: busy or preparation error retains the exact demand. The
    /// post-permit gate takes it once, including on callback error or expiry.
    /// False never creates or clears confirmation.
    pub(crate) fn request(
        &self,
        trigger: Trigger,
        confirmation: Option<TargetBinding>,
    ) -> RequestDisposition {
        self.request_with_source(trigger, confirmation, None)
    }

    pub(crate) fn request_with_source(
        &self,
        trigger: Trigger,
        confirmation: Option<TargetBinding>,
        mut source: Option<MemoryBox<PreparedLegacyConfirmationSource>>,
    ) -> RequestDisposition {
        let mut control = self.shared.mailbox.lock();
        let disposition = control.demand_gate(confirmation);
        if disposition == RequestDisposition::Enqueued {
            control.enqueue(trigger, confirmation.is_some(), &mut source);
            self.shared.mailbox.wake.notify_one();
        }
        disposition
    }

    pub(crate) fn rebind(&self, binding: TargetBinding) -> RequestDisposition {
        let mut control = self.shared.mailbox.lock();
        let disposition = control.demand_gate(None);
        if disposition != RequestDisposition::Enqueued {
            return disposition;
        }
        if binding != control.binding {
            let Some(generation) = control.generation.checked_add(1) else {
                control.stopping = true;
                control.snapshot.liveness = super::super::DriverLiveness::Failed;
                self.shared.mailbox.wake.notify_one();
                return RequestDisposition::Failed;
            };
            control.publish_binding(binding, generation);
            control.snapshot.pending = true;
        }
        self.shared.mailbox.wake.notify_one();
        RequestDisposition::Enqueued
    }
}
