use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::lifecycle::admission::with_private_metadata;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;

use super::super::work::action::MetadataAction;

impl MetadataAction {
    pub(super) fn advance(
        &mut self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        let effects = self.update.effects()
            + if self.append.is_some() { 3 } else { 0 }
            + if self.reset { 2 } else { 0 };
        with_private_metadata(
            &mut self.metadata,
            grant,
            effects,
            &mut |mutation, grant| {
                if let Some(proof) = &self.append {
                    mutation.append_frame(0, &**proof, grant)?;
                }
                if self.reset {
                    mutation.reset_stream(GENERATION_PROOF_BYTES as u64, grant)?;
                }
                mutation.publish_control(&self.update, grant)
            },
        )?;
        report.mutated_entries += 1;
        Ok(())
    }
}
