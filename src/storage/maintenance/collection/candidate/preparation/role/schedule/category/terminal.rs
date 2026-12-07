use super::super::super::super::super::prepare_terminal_candidate;
use super::{CandidateError, CandidateReport, Category, MaintenanceCursor, Role, Work};

impl Role<'_> {
    pub(super) fn terminal_candidate(
        &self,
        category: Category,
        cursor: &MaintenanceCursor,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let selected = prepare_terminal_candidate(
            self.request.target,
            self.domain,
            self.request.memory,
            self.request.cancel,
            report,
            category,
            cursor.after(category),
        )?;
        report.checked_categories |= 1 << (category as u8);
        Ok(selected)
    }
}
