use super::super::super::super::idle_control_cursor;
use super::super::metadata::Slot;
use super::{CandidateError, CandidatePreparationState, CandidateReport, Role, Work};

impl Role<'_> {
    pub(super) fn idle(
        &self,
        slot: Slot,
        state: &mut CandidatePreparationState,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let payload = slot
            .metadata
            .payload()
            .ok_or(CandidateError::InvalidEvidence)?;
        if let Some(cursor) = idle_control_cursor(payload, slot.scope)? {
            return self.schedule(slot, cursor, state, report);
        }
        self.artifact(None, report)
    }
}
