use super::super::work::TerminalWork;
use super::{CandidateReport, FixedControlError, MutationGrant};
use crate::storage::maintenance::lifecycle::controls::with_terminal_workspace;

impl TerminalWork {
    pub(in crate::storage::maintenance::collection::candidate) fn advance(
        &mut self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        let retirement = &self.retirement;
        let effects = retirement.parent.depth + 25;
        with_terminal_workspace(&mut self.ready, grant, effects, &mut |lease, grant| {
            retirement.apply(lease, grant, report)
        })
        .map(|_| ())
    }
}
