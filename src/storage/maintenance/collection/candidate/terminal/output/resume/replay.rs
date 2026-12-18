use super::super::wire::WORKSPACE_RETIRE_BYTES;
use super::Recovery;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};

impl Recovery<'_> {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) fn resume(
        mut self,
        tail: &[u8],
        report: &mut CandidateReport,
    ) -> Result<bool, CandidateError> {
        if tail.len() > 3 * WORKSPACE_RETIRE_BYTES {
            report.unknown = true;
            return Ok(false);
        }
        for (index, frame) in tail
            .as_chunks::<WORKSPACE_RETIRE_BYTES>()
            .0
            .iter()
            .enumerate()
        {
            if !self.apply_receipt_frame(frame, index as u8 + 1, report)? {
                return Ok(false);
            }
        }
        if !self.accept_tail(tail, report) {
            return Ok(false);
        }
        report.pending = true;
        report.reasons |= 1 << 7;
        Ok(true)
    }
}
