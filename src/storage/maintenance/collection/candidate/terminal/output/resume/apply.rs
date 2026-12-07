mod checkpoint;

use super::super::wire;
use super::WORKSPACE_RETIRE_BYTES;
use crate::storage::maintenance::collection::candidate::terminal::output::resume::Recovery;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};

impl Recovery<'_> {
    pub(super) fn apply_receipt_frame(
        &mut self,
        frame: &[u8; WORKSPACE_RETIRE_BYTES],
        stage: u8,
        report: &mut CandidateReport,
    ) -> Result<bool, CandidateError> {
        if !wire::valid(
            frame,
            self.retirement,
            stage,
            self.source_epoch,
            self.admission_epoch,
        ) {
            report.unknown = true;
            return Ok(false);
        }
        if stage == 1 && !self.accept_payload_facts(frame) {
            return Ok(false);
        }
        if !self.restore_payload_stamp(frame)? {
            return Ok(false);
        }
        if stage > 1 && !self.matches_payload_facts(frame) {
            return Ok(false);
        }
        self.retirement.stage = stage;
        Ok(true)
    }
}
