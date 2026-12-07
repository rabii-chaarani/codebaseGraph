use super::Plan;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::{CandidateReport, LeafAction};
use crate::storage::maintenance::lifecycle::admission::{
    with_prepared_canonical, PreparedCanonical,
};

pub(in crate::storage::maintenance::collection::candidate::advance) fn advance(
    ready: &mut PreparedCanonical,
    mut plan: Plan<'_>,
    grant: &mut MutationGrant,
    report: &mut CandidateReport,
    needs_disposal: &mut bool,
) -> Result<(), FixedControlError> {
    let mut changed = false;
    let result = with_prepared_canonical(ready, grant, 28, &mut |mutation, grant| {
        plan.apply(mutation, grant, report, &mut changed)
    });
    if changed {
        report.mutated_entries = report.mutated_entries.saturating_add(1);
        if matches!(plan.action, LeafAction::UnlinkPayload) {
            *needs_disposal = true;
            report.reclaimed_entries = report.reclaimed_entries.saturating_add(1);
            report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(plan.leaf.byte_len);
        }
    }
    result.map(|_| ())
}
