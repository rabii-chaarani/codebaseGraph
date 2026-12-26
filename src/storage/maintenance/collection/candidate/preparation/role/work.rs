mod artifact;
mod generation;
mod legacy;

use super::super::super::admission;
use super::super::super::{CandidateError, CandidatePreparationState, CandidateReport, Work};
use super::Role;
use crate::storage::maintenance::collection::backup;

impl Role<'_> {
    pub(super) fn backup(
        &self,
        state: &mut CandidatePreparationState,
    ) -> Result<Option<Work>, CandidateError> {
        backup::prepare_work(
            self.request.target,
            self.request.binding,
            self.domain,
            self.expected,
            &mut state.backup,
            self.request.memory,
            self.request.cancel,
        )
        .map(|option| option.map(Work::Backup))
        .map_err(admission)
    }
}
