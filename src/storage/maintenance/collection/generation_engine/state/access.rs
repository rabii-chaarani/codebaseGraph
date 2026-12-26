use crate::storage::maintenance::collection::candidate::CandidateReport;

use super::super::work::GenerationWork;
use super::GenerationPreparationState;

impl GenerationPreparationState {
    pub(crate) fn clear(&mut self) {
        self.observed = None;
    }
    pub(crate) fn take_observation(&mut self) -> Option<CandidateReport> {
        self.observed.take()
    }
    pub(crate) fn has_parked_payloads(&self) -> bool {
        false
    }
}

pub(crate) fn finish_work(_work: &mut GenerationWork, _state: &mut GenerationPreparationState) {}
