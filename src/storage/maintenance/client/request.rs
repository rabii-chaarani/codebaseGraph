use {
    crate::storage::maintenance::collection::scheduler::RequestDisposition,
    crate::storage::maintenance::collection::scheduler::TargetBinding,
    crate::storage::maintenance::collection::scheduler::Trigger,
};

use super::super::confirmation_source::prepare_confirmation_source;
use super::MaintenanceClient;

impl<A> MaintenanceClient<A> {
    pub(crate) fn request(&self, trigger: Trigger, confirm: bool) -> RequestDisposition {
        let confirm = confirm && self.target.accepts_legacy_confirmation();
        let Some(binding) = self.observer.snapshot().binding else {
            return if confirm {
                RequestDisposition::UnboundConfirmation
            } else {
                self.handle.request(trigger, None)
            };
        };
        if confirm {
            return self.request_confirmation(trigger, binding);
        }
        self.handle.rebind(binding);
        self.handle.request_with_source(trigger, None, None)
    }

    pub(super) fn request_confirmation(
        &self,
        trigger: Trigger,
        binding: TargetBinding,
    ) -> RequestDisposition {
        let Some(_capture) = self.handle.begin_source_capture() else {
            return RequestDisposition::UnboundConfirmation;
        };
        let Some(source) = prepare_confirmation_source(self.target.target(), &self.memory) else {
            return RequestDisposition::UnboundConfirmation;
        };
        self.handle.rebind(binding);
        self.handle
            .request_with_source(trigger, Some(binding), Some(source))
    }
}
