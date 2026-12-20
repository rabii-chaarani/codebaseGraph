use std::fs::File;

use crate::storage::locks::{FileIdentity, FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;

use super::super::super::errors::fixed_invalid;
use super::super::super::transport::binding;
use super::super::super::transport::names::BINDING;
use super::super::super::transport::Transport;

pub(super) struct PendingControls {
    pub(super) transport: Transport,
    _binding_file: File,
}

pub(super) fn load(
    root: &RootedDirectory,
    reference: (FileIdentity, FileIdentity, [u8; 32], FileIdentity),
    memory: &CleanupMemory,
) -> Result<Option<PendingControls>, FixedControlError> {
    let Some(binding_file) =
        crate::storage::maintenance::missing_as_none(root.open_readonly_file(BINDING))?
    else {
        return Ok(None);
    };
    let binding = binding::decode(&binding_file)?;
    let transport = Transport::prepare(
        root,
        reference,
        binding.stream.ok_or_else(fixed_invalid)?,
        memory,
    )?;

    Ok(Some(PendingControls {
        transport,
        _binding_file: binding_file,
    }))
}
