use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::maintenance::collection::candidate::advance_candidate,
    crate::storage::maintenance::collection::candidate::CandidateStatus,
    crate::storage::maintenance::collection::candidate::PreparedCandidate,
};
use {
    crate::storage::maintenance::collection::scheduler::AttemptOutcome,
    crate::storage::maintenance::collection::scheduler::DriverError,
    crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation,
};

use super::MaintenanceController;

mod finish;

impl<A> MaintenanceController<A> {
    pub(super) fn mutate_candidate(
        &mut self,
        work: &PreparedCandidate,
        grant: &mut MutationGrant,
        confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<AttemptOutcome, DriverError> {
        let starting_entries = grant.remaining_entries();
        let result = advance_candidate(work.borrow_hot_frame(), grant, confirmation);
        self.observer.update(|observation| {
            observation.mutation_attempted_entries =
                Some(starting_entries.saturating_sub(grant.remaining_entries()));
        });
        let advance = result.map_err(|error| {
            let failure = self.failed(error);
            if failure == DriverError::ResourceLimit {
                failure
            } else {
                DriverError::Mutation
            }
        })?;
        self.last_advance = Some(advance);
        self.observer.update(|observation| {
            observation.attempt_report = Some(advance.report);
        });
        Ok(candidate_outcome(advance.status))
    }
}

fn candidate_outcome(status: CandidateStatus) -> AttemptOutcome {
    match status {
        CandidateStatus::Complete => AttemptOutcome::Complete,
        CandidateStatus::Pending | CandidateStatus::NeedsDisposal => AttemptOutcome::Pending,
        CandidateStatus::Deferred => AttemptOutcome::Deferred,
    }
}
