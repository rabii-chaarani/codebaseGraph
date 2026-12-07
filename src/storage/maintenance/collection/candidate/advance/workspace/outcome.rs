use super::gate;
use crate::storage::maintenance::collection::candidate::CandidateReport;

pub(super) fn account(progress: gate::WorkspaceRemovalProgress, report: &mut CandidateReport) {
    if progress == gate::WorkspaceRemovalProgress::Complete {
        report.mutated_entries = report.mutated_entries.saturating_add(1);
        report.reclaimed_entries = report.reclaimed_entries.saturating_add(1);
    }
}
