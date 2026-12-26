use super::{directories, initial::Input, seals};
use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, MaintenanceTarget, PreparedCanonical,
};

mod state;

pub(super) fn finish(
    target: &MaintenanceTarget,
    input: Input,
) -> Result<PreparedCanonical, AdmissionError> {
    let Input {
        epoch,
        binding,
        layout,
        mut resources,
    } = input;
    let seals = seals::capture(
        &epoch,
        &binding,
        layout.worker,
        layout.state_lock,
        &mut resources,
    )?;
    let paths = directories::capture(
        target,
        epoch.frame().paths.root,
        layout.workspaces,
        &mut resources.scratch,
    )?;
    Ok(state::prepared(epoch, binding, seals, paths, resources))
}
