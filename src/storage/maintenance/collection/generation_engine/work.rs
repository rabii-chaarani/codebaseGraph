use crate::storage::maintenance::collection::candidate::CandidateReport;

pub(super) mod action;
pub(super) mod leaf;
pub(super) mod metadata;
pub(super) mod ready;
pub(super) mod update;

use action::Action;

pub(crate) struct GenerationWork {
    pub(super) action: Action,
    pub(super) report: CandidateReport,
}

pub(super) fn pending() -> CandidateReport {
    CandidateReport {
        pending: true,
        reasons: 1 << 7,
        ..CandidateReport::default()
    }
}
