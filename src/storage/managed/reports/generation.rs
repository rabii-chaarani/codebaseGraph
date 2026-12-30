use super::ManagedJanitorReport;
impl ManagedJanitorReport {
    pub(in crate::storage::managed) fn defer_generation_collection(&mut self) {
        self.pending = true;
        self.legacy.retired_pending = 1;
        self.legacy.retired_generations_pending = 1;
        self.deferred_reason = Some("managed_generation_collection_deferred");
    }
}
