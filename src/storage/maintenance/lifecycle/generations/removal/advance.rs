use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::GenerationCohortDone;
use crate::storage::maintenance::lifecycle::generations::admission_fault::admission_invalid;
use {
    crate::storage::maintenance::lifecycle::admission::with_scoped_reference_invalidation,
    crate::storage::maintenance::lifecycle::admission::AdmissionError,
};

use super::{GenerationRootOutcome, PreparedGenerationRootRemoval};

mod exclusion;
mod execute;
mod recheck;

impl PreparedGenerationRootRemoval {
    /// Includes fixed admission, complete bounded control transport, lock/name
    /// validation, exact unlink, namespace sync and final atomic empty removal.
    pub(crate) fn effect_entries(&self) -> usize {
        100
    }
    pub(crate) fn advance(
        &mut self,
        grant: &mut MutationGrant,
        callback_entries: usize,
        completed: &mut impl FnMut(
            &GenerationRootOutcome,
            &mut MutationGrant,
        ) -> Result<GenerationCohortDone, AdmissionError>,
    ) -> Result<GenerationRootOutcome, AdmissionError> {
        let site = exclusion::Site::acquire(self, grant)?;
        let mut check = recheck::bind(&site, &self.records, self.current, &mut self.binding);
        let mut completion = execute::Completion::new(
            &site,
            &self.records,
            self.proof_digest,
            &mut self.scratch,
            completed,
        );
        let effects = removal_budget(callback_entries)?;
        with_scoped_reference_invalidation(
            &mut self.scoped,
            None,
            grant,
            effects,
            &mut check,
            &mut |_, grant| completion.run(grant),
        )?;
        completion.outcome()
    }
}

fn removal_budget(callback_entries: usize) -> Result<usize, AdmissionError> {
    callback_entries
        .checked_add(48)
        .ok_or_else(admission_invalid)
}
