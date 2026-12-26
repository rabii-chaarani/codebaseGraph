use super::super::WorkspaceControl;
use super::{invalid_control_io, NativeError, WorkspaceDisposition, WorkspaceRegistration};
use {
    crate::storage::maintenance::lifecycle::controls::validate_metadata_creators,
    crate::storage::maintenance::lifecycle::controls::workspace_metadata_seal,
    crate::storage::maintenance::lifecycle::controls::WorkspacePhase,
};

pub(super) fn apply(
    registration: &WorkspaceRegistration,
    control: &mut WorkspaceControl,
    disposition: WorkspaceDisposition,
) -> Result<(), NativeError> {
    if control.phase == WorkspacePhase::NeedsRecovery {
        return Err(invalid_control_io().into());
    }
    control.admission_epoch = control
        .admission_epoch
        .checked_add(1)
        .ok_or_else(invalid_control_io)?;
    control.phase = WorkspacePhase::Quiescent;
    control.disposition = disposition;
    control.closed = control.registered;
    control.sealed_source = control.source_epoch;
    validate_metadata_creators(
        &registration.startup.root,
        registration.startup.scope.root,
        &control.metadata_creators,
    )?;
    control.metadata_seal =
        workspace_metadata_seal(&registration.startup.root, registration.startup.scope.root)?;
    Ok(())
}
