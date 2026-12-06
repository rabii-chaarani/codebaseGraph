use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::parent_controls::{self, ParentControls};
use super::super::prepared::PreparedWorkspaceRemoval;

mod child_guards;
mod namespace;
mod startup;

pub(super) struct Admission {
    pub(super) guards: [Option<FixedLockedFile>; 3],
    pub(super) root: Option<RootedDirectory>,
    pub(super) parent: RootedDirectory,
    _gate: FixedLockedFile,
    pub(super) controls: ParentControls,
}

pub(super) fn acquire(
    prepared: &mut PreparedWorkspaceRemoval,
    grant: &mut MutationGrant,
) -> Result<Admission, FixedControlError> {
    let controls = parent_controls::open(
        &prepared.paths.parent_root,
        prepared.transport.binding.root,
        &prepared.transport.source,
        &mut prepared.scratch,
        grant,
    )?;
    let gate = startup::lock(prepared, grant)?;
    let (parent, root) = namespace::open(prepared, grant)?;
    let guards = child_guards::lock(prepared, root.as_ref(), grant)?;
    Ok(Admission {
        guards,
        root,
        parent,
        _gate: gate,
        controls,
    })
}
