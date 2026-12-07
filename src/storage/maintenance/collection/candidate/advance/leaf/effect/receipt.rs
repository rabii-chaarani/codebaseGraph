mod directory;
mod missing;
mod prepare;

use super::Effect;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME;

impl Effect<'_, '_> {
    pub(super) fn unlink_receipt(
        &mut self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        let leaf = self.plan.leaf;
        let directory = &self.source.directory;
        let _receipt = self.verified_receipt(grant)?;
        grant.check_time()?;
        directory.unlink_file(ORIGIN_NAME, leaf.receipt)?;
        *self.changed = true;
        grant.check_time()?;
        directory.sync_namespace()?;
        if leaf.directory_created {
            self.remove_source_directory(grant, report)?;
        }
        Ok(())
    }
}
