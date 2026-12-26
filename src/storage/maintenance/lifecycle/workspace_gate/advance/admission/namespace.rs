use std::io::ErrorKind;

use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::super::errors::fixed_invalid;
use super::PreparedWorkspaceRemoval;

pub(super) fn open(
    prepared: &mut PreparedWorkspaceRemoval,
    grant: &mut MutationGrant,
) -> Result<(RootedDirectory, Option<RootedDirectory>), FixedControlError> {
    grant.take_entry()?;
    let parent = RootedDirectory::open_fixed(
        &prepared.paths.parent,
        prepared.spec.parent,
        true,
        &mut prepared.scratch,
    )?;
    grant.take_entry()?;
    let name = &prepared.spec.name[..usize::from(prepared.spec.name_len)];
    let root = match parent.open_directory(name) {
        Ok(root) if prepared.root_was_present && root.identity() == prepared.spec.root => {
            Some(root)
        }
        Err(error) if !prepared.root_was_present && error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
        _ => return Err(fixed_invalid()),
    };
    Ok((parent, root))
}
