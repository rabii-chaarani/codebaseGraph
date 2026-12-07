mod directory;
mod fifo;
mod regular;

use super::{Apply, CandidateReport, FixedControlError, MutationGrant};

impl Apply<'_> {
    pub(super) fn advance(
        &mut self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        if self.work.source.receipt_only {
            self.receipt_only(grant, report)
        } else if self.work.origin.fifo {
            self.fifo(grant, report)
        } else if self.work.origin.directory {
            self.directory(grant, report)
        } else {
            self.regular(grant, report)
        }
    }
}
