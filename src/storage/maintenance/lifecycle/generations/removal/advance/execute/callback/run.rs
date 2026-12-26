use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::GenerationCohortDone;
use crate::storage::maintenance::lifecycle::admission::AdmissionError;
use crate::storage::maintenance::lifecycle::generations::admission_fault::admission_invalid;

use super::Completion;
use super::GenerationRootOutcome;

impl<'a, F> Completion<'a, F>
where
    F: FnMut(
        &GenerationRootOutcome,
        &mut MutationGrant,
    ) -> Result<GenerationCohortDone, AdmissionError>,
{
    pub(in crate::storage::maintenance::lifecycle::generations::removal::advance) fn run(
        &mut self,
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        let outcome = self.remove(grant)?;
        self.removed = Some(outcome);
        let receipt = (self.completed)(self.removed.as_ref().unwrap(), grant)?;
        if !receipt.matches(
            self.site.root.identity(),
            self.evidence.records.origin.directory,
            self.evidence.proof_digest,
        ) {
            return Err(admission_invalid());
        }
        self.site
            .gate
            .finish_removed(&self.site.root, self.evidence, self.scratch, grant)
            .map_err(|_| admission_invalid())
    }
    fn remove(
        &mut self,
        grant: &mut MutationGrant,
    ) -> Result<GenerationRootOutcome, AdmissionError> {
        if let Some(directory) = &self.site.directory {
            let removed = self
                .site
                .gate
                .remove_closed_root(
                    &self.site.root,
                    directory,
                    self.evidence,
                    self.scratch,
                    grant,
                )
                .map_err(|_| admission_invalid())?;
            return Ok(GenerationRootOutcome::Removed { _removed: removed });
        }
        self.site
            .gate
            .complete_missing(&self.site.root, self.evidence, self.scratch, grant)
            .map_err(|_| admission_invalid())?;
        Ok(GenerationRootOutcome::RecoveredMissing)
    }
}
