use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::GenerationCohortDone;
use crate::storage::maintenance::lifecycle::admission::AdmissionError;
use crate::storage::maintenance::lifecycle::generations::admission_fault::admission_invalid;
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::closed::ClosedReceipts,
    crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch,
};

use super::{Completion, GenerationRootOutcome, Site};

impl<'a, F> Completion<'a, F>
where
    F: FnMut(
        &GenerationRootOutcome,
        &mut MutationGrant,
    ) -> Result<GenerationCohortDone, AdmissionError>,
{
    pub(in crate::storage::maintenance::lifecycle::generations::removal::advance) fn new(
        site: &'a Site,
        records: &'a ClosedReceipts,
        proof_digest: [u8; 32],
        scratch: &'a mut RemovalScratch,
        completed: &'a mut F,
    ) -> Self {
        Self {
            site,
            evidence: records.removal(proof_digest),
            scratch,
            completed,
            removed: None,
        }
    }

    pub(in crate::storage::maintenance::lifecycle::generations::removal::advance) fn outcome(
        self,
    ) -> Result<GenerationRootOutcome, AdmissionError> {
        self.removed.ok_or_else(admission_invalid)
    }
}
