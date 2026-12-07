use crate::storage::maintenance::collection::candidate::PreparedCandidate;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::collection::scheduler::AttemptOutcome,
    crate::storage::maintenance::collection::scheduler::Cancellation,
    crate::storage::maintenance::collection::scheduler::DriverError,
    crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation,
    crate::storage::maintenance::collection::scheduler::MaintenanceDriver,
    crate::storage::maintenance::collection::scheduler::TargetBinding,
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
