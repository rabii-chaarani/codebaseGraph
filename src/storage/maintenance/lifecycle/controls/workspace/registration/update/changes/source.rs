use super::super::{LockMode, LockedFile, ReferenceMutation, WorkspaceRegistration};
use super::{advance_epochs, invalid_control_io, NativeError, WorkspaceControl};
use crate::storage::maintenance::lifecycle::controls::WorkspacePhase;
impl WorkspaceRegistration {
    pub(crate) fn source_change(
        &self,
        owner: &LockedFile,
        mutation: &ReferenceMutation<'_>,
        publishing: bool,
        resolved: bool,
    ) -> Result<(), NativeError> {
        self.update(owner, mutation, LockMode::Shared, &mut |control| {
            apply(control, publishing, resolved)
        })
    }
}

fn apply(
    control: &mut WorkspaceControl,
    publishing: bool,
    resolved: bool,
) -> Result<(), NativeError> {
    if matches!(
        control.phase,
        WorkspacePhase::OwnerTerminal
            | WorkspacePhase::Closing
            | WorkspacePhase::Quiescent
            | WorkspacePhase::Retiring
            | WorkspacePhase::Removing
    ) {
        return Ok(());
    }
    if control.phase == WorkspacePhase::NeedsRecovery && !resolved {
        return Err(invalid_control_io().into());
    }
    advance_epochs(control)?;
    control.phase = if publishing {
        WorkspacePhase::NeedsRecovery
    } else {
        WorkspacePhase::Building
    };
    Ok(())
}
