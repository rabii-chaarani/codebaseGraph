use crate::error::NativeError;
use {
    crate::storage::maintenance::lifecycle::controls::invalid_control_io,
    crate::storage::maintenance::lifecycle::controls::WorkspaceControl,
};

mod metadata;
mod source;
mod terminal;

fn advance_epochs(control: &mut WorkspaceControl) -> Result<(), NativeError> {
    control.source_epoch = control
        .source_epoch
        .checked_add(1)
        .ok_or_else(invalid_control_io)?;
    control.admission_epoch = control
        .admission_epoch
        .checked_add(1)
        .ok_or_else(invalid_control_io)?;
    Ok(())
}
