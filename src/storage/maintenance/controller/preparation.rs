use crate::storage::maintenance::collection::budget::CleanupMemory;
use {
    crate::storage::maintenance::collection::candidate::CandidateError,
    crate::storage::maintenance::collection::candidate::PreparedCandidate,
};
use {
    crate::storage::maintenance::collection::scheduler::Cancellation,
    crate::storage::maintenance::collection::scheduler::DriverError,
    crate::storage::maintenance::collection::scheduler::TargetBinding,
};

use super::super::time::controller_unix_ms;
use super::MaintenanceController;

mod binding;
mod candidate;

impl<A> MaintenanceController<A> {
    pub(super) fn prepare_work(
        &mut self,
        binding: TargetBinding,
        cancellation: &Cancellation<'_>,
        memory: &CleanupMemory,
    ) -> Result<Option<PreparedCandidate>, DriverError> {
        self.last_advance = None;
        if cancellation.is_cancelled() {
            self.preparation.clear();
            return Err(self.failed(CandidateError::Cancelled));
        }
        self.observer.update(|observation| {
            observation.attempt_started_at_unix_ms = Some(controller_unix_ms());
            observation.attempt_finished_at_unix_ms = None;
            observation.attempt_report = None;
            observation.mutation_attempted_entries = None;
            observation.error = None;
        });
        self.refresh_binding(memory)?;
        if self.current_binding() != Some(binding) {
            return Err(self.failed(CandidateError::Stale));
        }
        self.observe_candidate(cancellation, memory)
    }
}
