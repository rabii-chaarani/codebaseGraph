mod update;

use super::super::super::super::terminal_work_address;
use super::{CandidateError, CandidateReport, MaintenanceCursor, Role, Slot, Work};
use crate::storage::maintenance::WorkCategory;

impl Role<'_> {
    pub(super) fn scheduled(
        &self,
        slot: Slot,
        mut cursor: MaintenanceCursor,
        work: Work,
        report: &mut CandidateReport,
    ) -> Result<Work, CandidateError> {
        let category = cursor.next_category();
        if !matches!(category, WorkCategory::Run | WorkCategory::Phase) {
            return Ok(work);
        }
        if let Some(address) = terminal_work_address(&work, self.domain, self.request.target) {
            cursor.inspected(category, address);
        } else {
            cursor.advance_empty(category);
        }
        report.pending = true;
        update::scheduled_terminal_work(
            slot.metadata,
            &slot.scope,
            &cursor,
            work,
            self.request.memory,
        )
    }
}
