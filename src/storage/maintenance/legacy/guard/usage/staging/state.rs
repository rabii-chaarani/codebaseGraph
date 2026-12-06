use super::super::super::{
    addresses::{STAGING_GATE, STAGING_OWNER, STAGING_STATE},
    observation::{observe_files_named, Observation},
    scope_kind::LegacyScopeKind,
};
use super::super::primary::recognized_source_binding;
use crate::error::NativeError;
use {crate::storage::locks::LockedFile, crate::storage::locks::RootedDirectory};

pub(super) fn verify(root: &RootedDirectory, gate: &LockedFile) -> Result<(), NativeError> {
    let (Ok(state), Ok(gate_file)) = (
        root.open_readonly_file(STAGING_STATE),
        root.open_readonly_file(STAGING_GATE),
    ) else {
        return Ok(());
    };
    match observe_files_named(root, &gate_file, &state, STAGING_OWNER) {
        Ok(observed) => check_phase(gate, &observed),
        Err(_) if recognized_source_binding(root, &gate_file, &state, STAGING_OWNER) => Err(
            NativeError::InvalidInput("legacy staging publication requires recovery".into()),
        ),
        Err(_) => Ok(()),
    }
}

fn check_phase(gate: &LockedFile, observed: &Observation) -> Result<(), NativeError> {
    if observed.binding.kind == LegacyScopeKind::NativeStaging
        && observed.binding.gate == gate.identity()?
        && !observed.record.permits_primary_use()
    {
        return Err(NativeError::InvalidInput(
            "legacy staging source is closed for maintenance".into(),
        ));
    }
    Ok(())
}
