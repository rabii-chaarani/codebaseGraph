use crate::storage::maintenance_admission::PreparedLegacyConfirmationSource;
use crate::storage::maintenance_budget::MemoryBox;

use super::super::{DriverLiveness, RequestDisposition, TargetBinding, Trigger};
use super::Control;

impl Control {
    pub(in crate::storage::maintenance_scheduler) fn demand_gate(
        &self,
        confirmation: Option<TargetBinding>,
    ) -> RequestDisposition {
        if self.snapshot.liveness == DriverLiveness::Failed {
            return RequestDisposition::Failed;
        }
        if self.stopping {
            return RequestDisposition::Stopped;
        }
        if confirmation.is_some_and(|binding| binding != self.binding) {
            return RequestDisposition::UnboundConfirmation;
        }
        RequestDisposition::Enqueued
    }

    pub(in crate::storage::maintenance_scheduler) fn enqueue(
        &mut self,
        trigger: Trigger,
        confirmed: bool,
        source: &mut Option<MemoryBox<PreparedLegacyConfirmationSource>>,
    ) {
        if confirmed {
            self.confirmation_source = source.take();
        }
        self.confirmation |= confirmed;
        self.scheduler.request(trigger);
        self.snapshot.requested = true;
        self.snapshot.pending = true;
    }
}
