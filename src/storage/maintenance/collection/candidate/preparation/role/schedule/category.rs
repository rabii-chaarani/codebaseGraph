mod terminal;
use super::{
    CandidateError, CandidatePreparationState, CandidateReport, MaintenanceCursor, Role, Work,
};
use crate::storage::maintenance::WorkCategory as Category;

impl Role<'_> {
    pub(super) fn category(
        &self,
        category: Category,
        cursor: &MaintenanceCursor,
        state: &mut CandidatePreparationState,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        match category {
            Category::Canonical => self.artifact(Some(category), report),
            Category::TemporaryOrBackup => match self.backup(state)? {
                Some(work) => Ok(Some(work)),
                None => self.artifact(Some(category), report),
            },
            Category::Run | Category::Phase => self.terminal_candidate(category, cursor, report),
            Category::Generation => self.observe_generation(state, report),
            Category::LegacyNative | Category::LegacySnapshot | Category::DefaultDirect => {
                self.legacy(state)
            }
        }
    }
}
