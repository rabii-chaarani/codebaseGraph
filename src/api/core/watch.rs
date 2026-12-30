use super::{maintenance::transient_maintenance_for_identity, ApiCore};
use crate::{
    api::context::RepositoryIdentity, storage::maintenance::collection::scheduler::Trigger,
};

impl ApiCore {
    pub(crate) fn after_manual_watch_attempt(&self, identity: &RepositoryIdentity) {
        if crate::api::syntax_v6() || identity.validate().is_err() {
            return;
        }
        if let Some(maintenance) = &self.maintenance {
            maintenance.request(Trigger::Completion, false);
        } else if !self.isolate_materialization {
            // Standalone API and CLI calls have no resident client. Use the
            // original bound identity rather than recapturing a retargeted
            // configuration from the selector.
            let _ = transient_maintenance_for_identity(identity, Trigger::Completion, false);
        }
    }
}
