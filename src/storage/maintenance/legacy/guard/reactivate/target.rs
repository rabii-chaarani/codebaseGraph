mod configured;
mod rooted;

use super::super::{
    binding::{read, Binding},
    scope_kind::LegacyScopeKind,
};
use super::SourceAddress;
use std::fs::File;
use {
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlScratch,
    crate::storage::locks::RootedDirectory,
};

pub(super) struct Target {
    pub(super) state: File,
    pub(super) root: RootedDirectory,
    pub(super) binding: Binding,
}

pub(super) fn open(
    address: &SourceAddress<'_>,
    scratch: &mut FixedControlScratch,
) -> Result<Option<Target>, FixedControlError> {
    let Some((root, state)) = rooted::open(address.parent, scratch)? else {
        return Ok(None);
    };
    let Some(binding) = read::read(&state).ok().filter(|binding| {
        binding.kind == LegacyScopeKind::DefaultDirect
            && configured::matches(
                address,
                binding.key,
                &binding.database[..binding.database_len],
            )
    }) else {
        return Ok(None);
    };
    Ok(Some(Target {
        state,
        root,
        binding,
    }))
}
