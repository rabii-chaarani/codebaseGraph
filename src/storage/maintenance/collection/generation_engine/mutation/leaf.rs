use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::lifecycle::admission::with_reserved_private_metadata;

#[cfg(test)]
use super::super::fault;
use super::super::work::action::LeafAction;

mod removal;

impl LeafAction {
    pub(super) fn advance(
        &mut self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        self.apply(grant)?;
        report.mutated_entries += 1;
        if self.detached {
            report.reclaimed_entries += 1;
            report.reclaimed_bytes += self.prepared.leaf().byte_len;
        }
        Ok(())
    }

    fn apply(&mut self, grant: &mut MutationGrant) -> Result<(), FixedControlError> {
        let stamp = self.prepared.leaf().stamp();
        #[cfg(test)]
        let fault_root = self.metadata.origin_scope().root;
        self.prepared
            .with_admitted(grant, 32, &mut |mutation, grant| {
                grant.check_time()?;
                if self.detached {
                    removal::unlink(mutation, &self.tombstone, &stamp)?;
                    #[cfg(test)]
                    fault::reach(fault_root, fault::Cut::AfterUnlink);
                } else {
                    removal::detach(mutation, &self.tombstone, &stamp)?;
                    #[cfg(test)]
                    fault::reach(fault_root, fault::Cut::AfterDetach);
                }
                with_reserved_private_metadata(
                    &mut self.metadata,
                    grant,
                    self.update.effects(),
                    &mut |metadata, grant| metadata.publish_control(&self.update, grant),
                )
            })?;
        Ok(())
    }
}
