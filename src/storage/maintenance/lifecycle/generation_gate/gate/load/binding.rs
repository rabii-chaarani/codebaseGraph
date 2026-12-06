use std::fs::File;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::CleanupMemory;

use crate::storage::maintenance::lifecycle::generation_gate::files::exact::exact;
use crate::storage::maintenance::lifecycle::generation_gate::gate::binding::GateBinding;

use super::{bootstrap, verify};
use crate::storage::maintenance::lifecycle::generation_gate::gate::parent::current_parent_scope;

pub(super) fn read(
    root: &RootedDirectory,
    file: &File,
    memory: &CleanupMemory,
    bootstrap_path: Option<&Path>,
) -> Result<Option<GateBinding>, NativeError> {
    let image = exact(file);
    let binding = match image.as_ref().ok().and_then(GateBinding::decode) {
        Some(binding) => binding,
        None if bootstrap::documented(root, bootstrap_path)? => return Ok(None),
        None => {
            return Err(NativeError::InvalidInput(
                "generation_gate_binding_unknown".into(),
            ))
        }
    };
    verify::binding(
        root,
        file,
        binding.managed,
        binding.binding,
        binding.generations,
    )?;
    if current_parent_scope(root, memory)? != binding.parent {
        return Err(verify::changed());
    }
    Ok(Some(binding))
}
