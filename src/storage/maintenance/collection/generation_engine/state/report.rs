use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::lifecycle::generations::discovery::report::GenerationReport;
use crate::storage::maintenance::WorkCategory;

pub(super) fn generations(observed: &GenerationReport) -> CandidateReport {
    CandidateReport {
        checked_categories: 1 << (WorkCategory::Generation as u8),
        inspected_entries: observed.inspected,
        unknown: observed.unknown != 0,
        reasons: u64::from(observed.unknown != 0),
        ..CandidateReport::default()
    }
}
