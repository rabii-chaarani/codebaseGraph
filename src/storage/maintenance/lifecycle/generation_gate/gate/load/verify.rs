use std::fs::File;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity, RootedDirectory};

pub(super) fn binding(
    root: &RootedDirectory,
    file: &File,
    managed: FileIdentity,
    binding: FileIdentity,
    generations: FileIdentity,
) -> Result<(), NativeError> {
    if root.identity() != managed
        || file_identity(file)? != binding
        || root.open_directory_readonly(b"generations")?.identity() != generations
    {
        return Err(changed());
    }
    Ok(())
}

pub(super) fn changed() -> NativeError {
    NativeError::InvalidInput("generation_gate_binding_changed".into())
}
