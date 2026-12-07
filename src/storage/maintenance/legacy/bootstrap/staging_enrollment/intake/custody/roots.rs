use super::PreparedLegacyStagingScope;
use crate::storage::locks::{FixedControlError, RootedDirectory};

pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) struct Roots {
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) staging:
        RootedDirectory,
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) root:
        RootedDirectory,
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
