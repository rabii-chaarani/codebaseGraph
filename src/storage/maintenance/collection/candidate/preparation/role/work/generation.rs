use super::{admission, CandidateError, CandidatePreparationState, CandidateReport, Role, Work};
use crate::storage::maintenance::collection::generation_engine;

impl Role<'_> {
    pub(in crate::storage::maintenance::collection::candidate::preparation::role) fn generation(
        &self,
        state: &mut CandidatePreparationState,
    ) -> Result<Option<Work>, CandidateError> {
        generation_engine::prepare_work(
            self.request.target,
            self.request.binding,
            self.domain,
            self.expected,
            &mut state.generations,
            self.request.memory,
            self.request.cancel,
        )
        .map(|option| option.map(Work::Generation))
        .map_err(admission)
    }

    pub(in crate::storage::maintenance::collection::candidate::preparation::role) fn observe_generation(
        &self,
        state: &mut CandidatePreparationState,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let mut selected = self.generation(state)?;
        if selected.is_none() {
            selected = self.managed_native(state)?;
        }
        if let Some(observed) = state.generations.take_observation() {
            report.checked_categories |= observed.checked_categories;
            report.inspected_entries = report
                .inspected_entries
                .saturating_add(observed.inspected_entries);
            report.unknown |= observed.unknown;
            report.deferred |= observed.deferred;
            report.reasons |= observed.reasons;
        }
        Ok(selected)
    }
}
