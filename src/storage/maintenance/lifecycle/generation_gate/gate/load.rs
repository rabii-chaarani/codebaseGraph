use std::io::ErrorKind;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::CleanupMemory;

use crate::storage::maintenance::lifecycle::generation_gate::gate::binding::GateBinding;
use crate::storage::maintenance::lifecycle::generation_gate::gate::names::binding::START_BINDING;

mod binding;
mod bootstrap;
mod verify;

pub(in crate::storage::maintenance::lifecycle::generation_gate) fn load_gate(
    root: &RootedDirectory,
    memory: &CleanupMemory,
    bootstrap_path: Option<&Path>,
) -> Result<Option<GateBinding>, NativeError> {
    match root.open_readonly_file(START_BINDING) {
        Ok(file) => binding::read(root, &file, memory, bootstrap_path),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            bootstrap::require_unpublished(root, bootstrap_path)?;
            Ok(None)
        }
        Err(error) => Err(error.into()),
    }
}
