mod append;
mod present;

use super::{Apply, CandidateReport, FixedControlError, MutationGrant};

impl Apply<'_> {
    pub(super) fn unlink_receipt(
        &self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        grant.check_time()?;
        self.registry
            .unlink_file(&self.work.receipt.name, self.work.origin.receipt)?;
        self.registry.sync_namespace()?;
        report.mutated_entries += 1;
        report.reclaimed_entries += 1;
        report.reclaimed_bytes = report
            .reclaimed_bytes
            .saturating_add(self.work.receipt.length);
        Ok(())
    }
}
