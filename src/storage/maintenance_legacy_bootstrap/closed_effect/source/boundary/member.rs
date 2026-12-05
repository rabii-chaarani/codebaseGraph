mod use_guard;

use super::Directories;
use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::{
    lock_entry, LegacySourceOwner, PreparedLegacyScope,
};

pub(super) struct MemberGuards {
    pub(super) root_use: FixedLockedFile,
    pub(super) native: FixedLockedFile,
    pub(super) family: FixedLockedFile,
}

pub(super) fn lock(
    prepared: &mut PreparedLegacyScope,
    owner: &LegacySourceOwner,
    dirs: &Directories,
    grant: &mut MutationGrant,
) -> Result<MemberGuards, FixedControlError> {
    let (family, native) = member_locks(prepared, &dirs.member, grant)?;
    let scratch = &mut prepared.scratch;
    let (root_use, _) = lock_entry(
        &prepared.root_use,
        prepared.entries[9],
        &dirs.artifact,
        scratch,
        grant,
    )?;
    use_guard::verify(owner, &root_use)?;
    Ok(MemberGuards {
        root_use,
        native,
        family,
    })
}

fn member_locks(
    prepared: &mut PreparedLegacyScope,
    member: &RootedDirectory,
    grant: &mut MutationGrant,
) -> Result<(FixedLockedFile, FixedLockedFile), FixedControlError> {
    let scratch = &mut prepared.scratch;
    let (family, _) = lock_entry(
        &prepared.family,
        prepared.entries[7],
        member,
        scratch,
        grant,
    )?;
    let (native, _) = lock_entry(
        &prepared.native,
        prepared.entries[8],
        member,
        scratch,
        grant,
    )?;
    Ok((family, native))
}
