use crate::storage::maintenance::collection::candidate::terminal::output::resume::Recovery;
use crate::storage::maintenance::collection::candidate::CandidateReport;

impl Recovery<'_> {
    pub(super) fn choose_receipt_phase(
        &mut self,
        tail: &[u8],
        report: &mut CandidateReport,
    ) -> bool {
        if self.retirement.stage == 0 && !self.held_payload && !self.retirement.source.receipt_only
        {
            if self.retirement.origin.directory || self.retirement.origin.fifo {
                report.unknown = true;
                return false;
            }
            // Producers may have consumed a temporary. Its receipt supplies no payload authority.
            self.retirement.source.receipt_only = true;
        }
        if self.retirement.source.receipt_only {
            if !tail.is_empty() {
                report.unknown = true;
                return false;
            }
            self.retirement.stage = 4;
        }
        true
    }
}
