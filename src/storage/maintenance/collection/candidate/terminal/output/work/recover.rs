use super::super::resume::Recovery;
use super::TerminalWork;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};

impl TerminalWork {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) fn resume_receipt(
        &mut self,
        tail: &[u8],
        report: &mut CandidateReport,
    ) -> Result<bool, CandidateError> {
        let recovery = Recovery {
            retirement: &mut self.retirement,
            held_payload: self.held_payload.is_some(),
            source_epoch: self.ready.source_epoch(),
            admission_epoch: self.ready.admission_epoch(),
        };
        recovery.resume(tail, report)
    }
}
