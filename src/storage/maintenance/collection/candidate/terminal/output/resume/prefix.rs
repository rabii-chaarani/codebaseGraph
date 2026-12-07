mod phase;

use super::super::wire::encode;
use super::WORKSPACE_RETIRE_BYTES;
use crate::storage::maintenance::collection::candidate::terminal::output::resume::Recovery;
use crate::storage::maintenance::collection::candidate::CandidateReport;

impl Recovery<'_> {
    pub(super) fn accept_tail(&mut self, tail: &[u8], report: &mut CandidateReport) -> bool {
        if !self.choose_receipt_phase(tail, report) {
            return false;
        }
        self.retirement.frame = encode(
            self.retirement,
            self.retirement.stage + 1,
            self.source_epoch,
            self.admission_epoch,
        );
        let complete = (tail.len() / WORKSPACE_RETIRE_BYTES) * WORKSPACE_RETIRE_BYTES;
        let partial = &tail[complete..];
        if partial != &self.retirement.frame[..partial.len()] {
            report.unknown = true;
            return false;
        }
        self.retirement.receipt.append_offset =
            (self.retirement.receipt.prefix_length + complete) as u64;
        true
    }
}
