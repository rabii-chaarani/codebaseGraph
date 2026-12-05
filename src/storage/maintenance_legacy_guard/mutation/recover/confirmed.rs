use super::super::super::source_file::matches;
mod header;

use super::super::super::super::locks::{FixedControlError, FixedControlProblem, RootedDirectory};
use super::super::super::binding::read;
use std::fs::File;

pub(super) fn read(
    root: &RootedDirectory,
    gate: &File,
    state: &File,
    owner_name: &[u8],
) -> Result<[u8; 32], FixedControlError> {
    let binding = read::read(state)?;
    let owner = root.open_readonly_file(owner_name)?;
    if root.identity() != binding.root
        || !matches(
            [gate, state, &owner],
            [binding.gate, binding.state, binding.owner],
        )?
        || !header::matches(gate, &owner, binding.nonce, binding.owner_nonce)?
    {
        return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
    }
    Ok(binding.nonce)
}
