use std::fs::File;
use std::path::Path;

use crate::{
    error::NativeError,
    storage::{
        locks::RootedDirectory,
        maintenance::{
            collection::budget::CleanupMemory,
            lifecycle::generation_gate::{
                files::exact::exact,
                gate::{binding::GateBinding, parent::current_parent_scope},
            },
        },
    },
};

use super::{bootstrap, verify};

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
