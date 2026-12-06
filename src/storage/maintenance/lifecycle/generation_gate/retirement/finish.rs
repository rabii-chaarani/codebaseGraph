use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::MutationGrant;

use crate::storage::maintenance::lifecycle::generation_gate::receipts::evidence::RemovalEvidence;
use crate::storage::maintenance::lifecycle::generation_gate::retirement::GenerationRetirementGate;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;

mod absence;

impl GenerationRetirementGate {
    pub(crate) fn complete_missing(
        &self,
        root: &RootedDirectory,
        evidence: RemovalEvidence<'_>,
        scratch: &mut RemovalScratch,
        grant: &mut MutationGrant,
    ) -> Result<(), NativeError> {
        if !scratch.matches_removal(evidence)
            || (scratch.initial_is_idle() && scratch.position < scratch.close_end)
        {
            return Err(NativeError::InvalidInput(
                "generation_missing_without_removal_intent".into(),
            ));
        }
        scratch.run(root, scratch.recovery_end, grant)?;
        absence::verify(
            root,
            self.binding.generations,
            &evidence.records.origin.generation,
            evidence.records.origin.generation_len,
        )
    }

    pub(crate) fn finish_removed(
        &self,
        root: &RootedDirectory,
        evidence: RemovalEvidence<'_>,
        scratch: &mut RemovalScratch,
        grant: &mut MutationGrant,
    ) -> Result<(), NativeError> {
        self.complete_missing(root, evidence, scratch, grant)?;
        scratch.run(root, scratch.count, grant)
    }
}
