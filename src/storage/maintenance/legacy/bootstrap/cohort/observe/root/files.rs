use crate::storage::{
    locks::{FixedControlError, RootedDirectory},
    maintenance::legacy::guard::{
        observe_files_named, LegacyPhase, LegacyScopeKind, Observation, ADMIN_GATE, ADMIN_OWNER,
        ADMIN_STATE,
    },
};
use std::fs::File;

pub(super) fn observe(
    root: &RootedDirectory,
) -> Result<Option<(File, File, Observation)>, FixedControlError> {
    let Some(state) = open(root, ADMIN_STATE)? else {
        return Ok(None);
    };
    let Some(gate) = open(root, ADMIN_GATE)? else {
        return Ok(None);
    };
    let Ok(control) = observe_files_named(root, &gate, &state, ADMIN_OWNER) else {
        return Ok(None);
    };
    if control.binding.kind != LegacyScopeKind::ManagedAdministration
        || control.record.phase != LegacyPhase::Preparing
    {
        return Ok(None);
    }
    Ok(Some((state, gate, control)))
}

fn open(root: &RootedDirectory, name: &[u8]) -> Result<Option<File>, FixedControlError> {
    match root.open_readonly_file(name) {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}
