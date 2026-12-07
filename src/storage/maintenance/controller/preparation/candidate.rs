use crate::storage::inventory::measurement;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use {
    crate::storage::maintenance::collection::candidate::prepare_candidate_with_state,
    crate::storage::maintenance::collection::candidate::CandidateError,
    crate::storage::maintenance::collection::candidate::CandidateReport,
    crate::storage::maintenance::collection::candidate::PreparedCandidate,
};
use {
    crate::storage::maintenance::collection::scheduler::Cancellation,
    crate::storage::maintenance::collection::scheduler::DriverError,
};

use super::{controller_unix_ms, MaintenanceController};

impl<A> MaintenanceController<A> {
    pub(super) fn observe_candidate(
        &mut self,
        cancellation: &Cancellation<'_>,
        memory: &CleanupMemory,
    ) -> Result<Option<PreparedCandidate>, DriverError> {
        self.measure_target(cancellation, memory)?;
        self.preparation
            .set_legacy_interest(cancellation.legacy_confirmation_pending());
        self.preparation
            .set_legacy_confirmation_metadata(cancellation.legacy_confirmation_metadata());
        let mut report = CandidateReport::default();
        let prepared = prepare_candidate_with_state(
            self.target.target(),
            self.binding
                .as_ref()
                .expect("retained current target witness"),
            &mut self.preparation,
            memory,
            &|| cancellation.is_cancelled(),
            &mut report,
        )
        .map_err(|error| self.failed(error))?;
        self.observer.update(|observation| {
            observation.report = report;
            observation.attempt_report = Some(report);
        });
        Ok(prepared)
    }

    fn measure_target(
        &self,
        cancellation: &Cancellation<'_>,
        memory: &CleanupMemory,
    ) -> Result<(), DriverError> {
        let measurement = measurement::observe(self.target.target(), memory, &|| {
            cancellation.is_cancelled()
        })
        .map_err(|_| self.failed(CandidateError::ResourceLimit))?;
        self.observer.update(|observation| {
            observation.measurement = Some(measurement);
            observation.observed_at_unix_ms = Some(controller_unix_ms());
        });

        Ok(())
    }
}
