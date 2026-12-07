use super::{admission, CandidateError, CandidatePreparationState, Role, Work};
use crate::storage::maintenance::legacy::{engine, generations_engine::LegacyNativeScope};

impl Role<'_> {
    pub(in crate::storage::maintenance::collection::candidate::preparation::role) fn legacy(
        &self,
        state: &mut CandidatePreparationState,
    ) -> Result<Option<Work>, CandidateError> {
        engine::prepare_work(
            self.request.target,
            self.request.binding,
            self.domain,
            self.expected,
            &mut state.legacy_jobs,
            self.request.memory,
            self.request.cancel,
        )
        .map(|option| option.map(Work::Legacy))
        .map_err(admission)
    }

    pub(super) fn managed_native(
        &self,
        state: &mut CandidatePreparationState,
    ) -> Result<Option<Work>, CandidateError> {
        engine::prepare_native_work(
            self.request.target,
            self.request.binding,
            self.domain,
            self.expected,
            &mut state.legacy_jobs,
            LegacyNativeScope::ManagedGeneration,
            self.request.memory,
            self.request.cancel,
        )
        .map(|option| option.map(Work::Legacy))
        .map_err(admission)
    }
}
