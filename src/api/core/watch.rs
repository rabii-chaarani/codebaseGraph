use super::{maintenance::MaintenanceCompletion, ApiCore};
use crate::api::contracts::{MaterializationRequest, OperationRequest};

impl ApiCore {
    pub(crate) fn after_manual_watch_attempt(&self, request: &MaterializationRequest) {
        {
            let mut completion = MaintenanceCompletion {
                client: self.maintenance.as_ref(),
            };
            completion.request();
        }
        // Standalone API and CLI calls have no resident client. Use the same
        // bounded transient maintenance opportunity as ordinary operations.
        let request = OperationRequest::Materialize(request.clone());
        let _ = self.summary(&request, false);
    }
}
