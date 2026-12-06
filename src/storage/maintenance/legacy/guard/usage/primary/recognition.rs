mod prefix;

pub(super) use prefix::read_bound_prefix;

use super::super::super::binding::read;
use super::super::super::source_file::matches;
use std::fs::File;
use {
    crate::storage::locks::read_coordination_incarnation, crate::storage::locks::FixedControlError,
    crate::storage::locks::RootedDirectory,
};

pub(in crate::storage::maintenance::legacy::guard::usage) fn recognized_source_binding(
    root: &RootedDirectory,
    gate: &File,
    state: &File,
    owner_name: &[u8],
) -> bool {
    let check = || -> Result<bool, FixedControlError> {
        let binding = read::read(state)?;
        // Recognition only vetoes primary access on uncertain publication;
        // source facts and effects still require the validated owner header.
        let owner = root.open_metadata_file(owner_name)?;
        Ok(binding.root == root.identity()
            && matches(
                [gate, state, &owner],
                [binding.gate, binding.state, binding.owner],
            )?
            && read_coordination_incarnation(gate).ok().flatten() == Some(binding.nonce))
    };
    check().unwrap_or(false)
}
