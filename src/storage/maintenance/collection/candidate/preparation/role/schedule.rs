mod category;
mod terminal;

use super::super::super::{CandidateError, CandidatePreparationState, CandidateReport, Work};
use super::metadata::Slot;
use super::Role;
use crate::storage::maintenance::MaintenanceCursor;

impl Role<'_> {
    pub(super) fn schedule(
        &self,
        slot: Slot,
        mut cursor: MaintenanceCursor,
        state: &mut CandidatePreparationState,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        for _ in 0..8 {
            let category = cursor.next_category();
            if let Some(work) = self.category(category, &cursor, state, report)? {
                return self.scheduled(slot, cursor, work, report).map(Some);
            }
            cursor.advance_empty(category);
        }
        report.observations_complete =
            !report.deferred && !report.unknown && report.checked_categories == u8::MAX;
        Ok(None)
    }
}
