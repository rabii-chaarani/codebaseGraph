use super::PreparedLegacyStagingScope;
use crate::storage::locks::{FixedControlError, RootedDirectory};

pub(super) struct Roots {
    pub(super) staging: RootedDirectory,
    pub(super) root: RootedDirectory,
}

pub(super) fn open(prepared: &mut PreparedLegacyStagingScope) -> Result<Roots, FixedControlError> {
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
    Ok(Roots { staging, root })
}
