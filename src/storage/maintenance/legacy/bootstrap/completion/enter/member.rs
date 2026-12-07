use super::super::super::{LegacySourceOwner, PreparedLegacyScope};
use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::legacy::guard::LegacyScopeKind;

pub(super) fn open<'a>(
    prepared: &mut PreparedLegacyScope,
    owner: &'a LegacySourceOwner,
    root: &RootedDirectory,
) -> Result<(RootedDirectory, &'a [u8]), FixedControlError> {
    if prepared.location.kind == LegacyScopeKind::ManagedGeneration {
        let parent = root.open_directory(b"generations")?;
        return Ok((parent, &owner.record.member_name[..owner.record.member_len]));
    }
    let parent = RootedDirectory::open_fixed(
        &prepared.location.root,
        owner.binding.root,
        true,
        &mut prepared.captured.scratch,
    )?;
    Ok((
        parent,
        &owner.binding.database[..owner.binding.database_len],
    ))
}
