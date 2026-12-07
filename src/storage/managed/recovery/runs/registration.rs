use super::super::RecoveryMode;
use super::claim::ReplayClaim;
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::controls::WorkspaceRegistration;
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;
use crate::storage::managed::reports::{ManagedJanitorReport, ManagedJanitorStage};
use std::ops::ControlFlow;
use std::path::Path;

pub(super) fn read_registration(
    path: &Path,
    claim: &ReplayClaim,
    report: &mut ManagedJanitorReport,
    mode: RecoveryMode,
    mutation: &ReferenceMutation<'_>,
) -> ControlFlow<(), Option<WorkspaceRegistration>> {
    // Damage to optional registration cannot preempt required journal replay.
    // A verified terminal control is the replay receipt.
    match mode {
        RecoveryMode::Required => match registration_and_terminal(path, claim, mutation) {
            Ok((_, true)) => {
                report.pending = true;
                report.observation_complete = false;
                ControlFlow::Break(())
            }
            Ok((registration, false)) => ControlFlow::Continue(registration),
            Err(error) => {
                report.issue(ManagedJanitorStage::TerminalRunRemoval, error, true);
                ControlFlow::Continue(None)
            }
        },
        #[cfg(test)]
        RecoveryMode::Cleanup => ControlFlow::Continue(None),
    }
}

fn registration_and_terminal(
    path: &Path,
    claim: &ReplayClaim,
    mutation: &ReferenceMutation<'_>,
) -> Result<(Option<WorkspaceRegistration>, bool), NativeError> {
    let registration =
        WorkspaceRegistration::recover_run(path, &claim.domain, &claim.lease, mutation)?;
    let terminal = registration
        .as_ref()
        .map(WorkspaceRegistration::terminal_complete)
        .transpose()?
        .unwrap_or(false);
    Ok((registration, terminal))
}
