use super::{ManagedJanitorReport, ManagedJanitorStage};
use crate::error::NativeError;

impl ManagedJanitorReport {
    pub(crate) fn record_generation_disposition_failure(&mut self, error: NativeError) {
        #[cfg(test)]
        if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
            eprintln!("generation disposition failed: {error:?}");
        }
        self.issue(ManagedJanitorStage::GenerationDisposition, error, true);
    }

    pub(in crate::storage::managed) fn defer_generation_collection(&mut self) {
        self.pending = true;
        self.legacy.retired_pending = 1;
        self.legacy.retired_generations_pending = 1;
        self.deferred_reason = Some("managed_generation_collection_deferred");
    }
}
