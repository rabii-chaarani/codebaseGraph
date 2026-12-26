use super::*;
impl ApiCore {
    pub(super) fn unbound(
        &self,
        request: &OperationRequest,
        confirmation: bool,
        handled_confirmation: Option<bool>,
    ) -> bool {
        use crate::storage::maintenance::collection::scheduler::Trigger;
        if let Some(bound) = handled_confirmation {
            confirmation && !bound
        } else if let Some(maintenance) = &self.maintenance {
            if matches!(request, OperationRequest::Health(_)) {
                let disposition = maintenance.request(Trigger::Health, confirmation);
                confirmation
                    && disposition
                        != crate::storage::maintenance::collection::scheduler::RequestDisposition::Enqueued
            } else {
                false
            }
        } else {
            false
        }
    }
}
