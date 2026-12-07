use super::super::super::{CandidateError, CandidatePreparationState, CandidateReport, Work};
use super::Role;

impl Role<'_> {
    #[inline(never)]
    pub(in crate::storage::maintenance::collection::candidate::preparation) fn prepare(
        &self,
        state: &mut CandidatePreparationState,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let Some(slot) = self.metadata() else {
            return self.artifact(None, report);
        };
        if let Some(update) = self.recovery(&slot.metadata)? {
            super::super::super::deferred(report, 7);
            return Ok(Some(Work::Metadata {
                prepared: slot.metadata,
                update: super::metadata::box_update(update, self.request.memory)?,
                append: None,
                reset: None,
            }));
        }
        let Some(payload) = slot.metadata.payload() else {
            return self.artifact(None, report);
        };
        match classify(payload) {
            Resume::Backup => self.backup(state),
            Resume::Legacy => self.legacy(state),
            Resume::Generation => self.generation(state),
            Resume::Other => self.idle(slot, state, report),
        }
    }
}

mod classify;
mod idle;
use classify::{classify, Resume};
