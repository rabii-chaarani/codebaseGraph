use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::lifecycle::admission::with_reserved_private_metadata;

#[cfg(test)]
use super::super::fault;
use super::super::work::action::RootAction;

impl RootAction {
    pub(super) fn advance(
        &mut self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        #[cfg(test)]
        let fault_root = self.metadata.origin_scope().root;
        self.prepared
            .advance(grant, self.completion.effects(), &mut |_outcome, grant| {
                #[cfg(test)]
                fault::reach(fault_root, fault::Cut::AfterRootRemoval);
                let mut done = None;
                with_reserved_private_metadata(
                    &mut self.metadata,
                    grant,
                    self.completion.effects(),
                    &mut |mutation, grant| {
                        done = Some(self.completion.publish(mutation, grant)?);
                        Ok(())
                    },
                )?;
                #[cfg(test)]
                fault::reach(fault_root, fault::Cut::AfterDurableDone);
                done.ok_or(FixedControlError::Invalid(FixedControlProblem::Changed))
            })?;
        report.mutated_entries += 1;
        report.reclaimed_entries += 1;
        Ok(())
    }
}
