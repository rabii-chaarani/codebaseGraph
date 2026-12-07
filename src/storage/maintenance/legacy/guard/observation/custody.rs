mod gate;
mod owner;
pub(super) mod stamps;

use super::super::binding::{image::BINDING_BYTES, read::read_into};
use super::facts::BoundState;
use std::fs::File;
use {crate::storage::locks::FixedControlError, crate::storage::locks::RootedDirectory};

pub(super) fn read(
    root: &RootedDirectory,
    gate: &File,
    state: &File,
    owner_name: &[u8],
    owner: &File,
    bytes: &mut [u8; BINDING_BYTES],
) -> Result<BoundState, FixedControlError> {
    let stamps = stamps::read(gate, state)?;
    let binding = read_into(state, bytes)?;
    gate::verify(
        root,
        gate,
        stamps.gate.identity(),
        stamps.state.identity(),
        [binding.root, binding.gate, binding.state],
        binding.nonce,
    )?;
    owner::verify(root, owner, owner_name, binding.owner, binding.owner_nonce)?;
    Ok(BoundState { binding, stamps })
}
