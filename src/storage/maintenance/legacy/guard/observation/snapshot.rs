use super::super::binding::image::BINDING_BYTES;
use super::{birth, custody, selection, Observation};
use std::fs::File;
use {crate::storage::locks::FixedControlError, crate::storage::locks::RootedDirectory};

pub(in crate::storage::maintenance::legacy::guard) fn observe_source_snapshot(
    root: &RootedDirectory,
    gate: &File,
    state: &File,
    owner_name: &[u8],
    owner: &File,
    allow_pending: bool,
) -> Result<Observation, FixedControlError> {
    let mut bytes = [0; BINDING_BYTES];
    let bound = custody::read(root, gate, state, owner_name, owner, &mut bytes)?;
    let binding = bound.binding;
    let (record, commit, pending) = selection::read_current(state, &binding.nonce, allow_pending)?;
    birth::require_committed(root, state, &binding, &bytes)?;
    let state_stamp = bound.stamps.recheck(state, gate)?;
    Ok(Observation {
        binding,
        record,
        commit,
        state_stamp,
        pending,
    })
}
