use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::lifecycle::generations::discovery::report::GenerationReport;

mod access;
mod report;

pub(crate) use access::finish_work;

#[derive(Default)]
pub(crate) struct GenerationPreparationState {
    pub(super) observed: Option<CandidateReport>,
}

impl GenerationPreparationState {
    pub(super) fn record_generations(&mut self, observed: &GenerationReport) {
        self.observed = Some(report::generations(observed));
    }
}
