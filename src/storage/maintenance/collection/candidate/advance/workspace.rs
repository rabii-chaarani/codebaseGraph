mod outcome;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};
use crate::storage::maintenance::lifecycle::{controls, workspace_gate as gate};

pub(super) fn advance(
    terminal: &mut Option<MemoryBox<controls::PreparedTerminalWorkspace>>,
    removal: &mut gate::PreparedWorkspaceRemoval,
    grant: &mut MutationGrant,
    report: &mut CandidateReport,
) -> Result<Result<(), FixedControlError>, CandidateError> {
    let progress = if removal.is_initial() {
        gate::begin_workspace_root_removal(
            terminal.as_mut().ok_or(CandidateError::InvalidEvidence)?,
            removal,
            grant,
        )
    } else {
        gate::advance_workspace_root_removal(removal, grant, 0, &mut |outcome, _grant| {
            // Consume the actual outcome before the gate records durable Idle.
            let _closed = (
                outcome.root_identity(),
                outcome.incarnation(),
                outcome.source_epoch(),
            );
            Ok(())
        })
    };
    Ok(progress.map(|progress| outcome::account(progress, report)))
}
