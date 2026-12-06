use super::super::super::{LegacySourceOwner, PreparedLegacyStagingScope};
use super::super::gate;
use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::guard::STAGING_STATE;
use std::fs::File;

pub(super) struct Custody {
    _state: File,
    pub(super) gate: FixedLockedFile,
    pub(super) staging: RootedDirectory,
    pub(super) root: RootedDirectory,
}

pub(super) fn open(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &LegacySourceOwner,
    grant: &mut MutationGrant,
) -> Result<Custody, FixedControlError> {
    let scratch = &mut prepared.scratch;
    let root = RootedDirectory::open_fixed(
        &prepared.root,
        prepared.root_stamp.identity(),
        true,
        scratch,
    )?;
    let staging = RootedDirectory::open_fixed(
        &prepared.staging,
        prepared.staging_stamp.identity(),
        true,
        scratch,
    )?;
    grant.take_entry()?;
    let gate = gate::exclusive(&prepared.paths[0], scratch)?;
    let state = root.open_existing(STAGING_STATE)?;
    owner.matches_current_files(&root, gate.file(), &state)?;
    Ok(Custody {
        _state: state,
        gate,
        staging,
        root,
    })
}
