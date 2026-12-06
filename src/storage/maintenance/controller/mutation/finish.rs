use {
    crate::storage::maintenance::collection::candidate::finish_candidate,
    crate::storage::maintenance::collection::candidate::PreparedCandidate,
};
use {
    crate::storage::maintenance::collection::scheduler::AttemptOutcome,
    crate::storage::maintenance::collection::scheduler::Cancellation,
    crate::storage::maintenance::collection::scheduler::DriverError,
};

use super::{candidate_outcome, MaintenanceController};

impl<A> MaintenanceController<A> {
    pub(in crate::storage::maintenance::controller) fn finish_candidate(
        &mut self,
        work: &mut PreparedCandidate,
        outcome: AttemptOutcome,
        cancellation: &Cancellation<'_>,
    ) -> Result<AttemptOutcome, DriverError> {
        let Some(advance) = self.last_advance.take() else {
            return Ok(outcome);
        };
        let report = finish_candidate(work, advance, &mut self.preparation, &|| {
            cancellation.is_cancelled()
        })
        .map_err(|error| self.failed(error))?;
        self.observer.update(|observation| {
            observation.report = report;
            observation.attempt_report = Some(report);
        });
        if cancellation.is_cancelled() {
            return Ok(AttemptOutcome::Cancelled);
        }
        if report.pending {
            Ok(AttemptOutcome::Pending)
        } else {
            Ok(candidate_outcome(advance.status))
        }
    }
}
