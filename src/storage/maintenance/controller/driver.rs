use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_candidate::PreparedCandidate;
use crate::storage::maintenance_scheduler::{
    AttemptOutcome, Cancellation, DriverError, LegacyQuiescenceConfirmation, MaintenanceDriver,
    TargetBinding,
};

use super::MaintenanceController;

impl<A> MaintenanceDriver for MaintenanceController<A> {
    type Work = PreparedCandidate;

    fn completed(&mut self, _outcome: AttemptOutcome) {
        self.observer.record_completion();
    }

    fn desired_binding(&self) -> Option<TargetBinding> {
        self.current_binding()
    }

    fn prepare(
        &mut self,
        binding: TargetBinding,
        cancellation: &Cancellation<'_>,
        memory: &CleanupMemory,
    ) -> Result<Option<Self::Work>, DriverError> {
        self.prepare_work(binding, cancellation, memory)
    }

    fn requires_legacy_confirmation(&self, work: &Self::Work) -> bool {
        work.requires_legacy_confirmation()
    }

    fn source_payloads_parked(&self) -> bool {
        self.preparation.has_parked_payloads()
    }

    fn mutate(
        &mut self,
        work: &Self::Work,
        grant: &mut MutationGrant,
        confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<AttemptOutcome, DriverError> {
        self.mutate_candidate(work, grant, confirmation)
    }

    fn finish(
        &mut self,
        work: &mut Self::Work,
        outcome: AttemptOutcome,
        cancellation: &Cancellation<'_>,
        _: &CleanupMemory,
    ) -> Result<AttemptOutcome, DriverError> {
        self.finish_candidate(work, outcome, cancellation)
    }
}
