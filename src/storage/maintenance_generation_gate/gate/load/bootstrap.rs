use std::io::ErrorKind;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::layout::managed::ManagedLayout;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance_ownership::ReferenceDomain;

use crate::storage::maintenance_generation_gate::gate::names::lock::START_GATE;

mod controls;

pub(super) fn documented(root: &RootedDirectory, path: Option<&Path>) -> Result<bool, NativeError> {
    let Some(path) = path else {
        return Ok(false);
    };
    let domain = ReferenceDomain::managed(&ManagedLayout::new(path))?;
    domain
        .staged_generation_gate(root)
        .map_err(|_| NativeError::InvalidInput("generation_gate_bootstrap_unverified".into()))
}

pub(super) fn require_unpublished(
    root: &RootedDirectory,
    path: Option<&Path>,
) -> Result<(), NativeError> {
    match root.open_readonly_file(START_GATE) {
        Ok(_) if documented(root, path)? => Ok(()),
        Ok(_) => Err(NativeError::InvalidInput(
            "generation_gate_incomplete".into(),
        )),
        Err(error) if error.kind() == ErrorKind::NotFound => controls::require_absent(root),
        Err(error) => Err(error.into()),
    }
}
