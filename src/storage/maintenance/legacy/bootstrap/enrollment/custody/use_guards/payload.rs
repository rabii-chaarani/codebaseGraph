use super::{Directories, FixedControlError, FixedLockedFile, MutationGrant, PreparedLegacyScope};
use crate::storage::maintenance::legacy::bootstrap::lock_entry;

pub(super) fn acquire(
    prepared: &mut PreparedLegacyScope,
    directories: &Directories,
    grant: &mut MutationGrant,
) -> Result<[FixedLockedFile; 3], FixedControlError> {
    let captured = &mut prepared.captured;
    let scratch = &mut captured.scratch;
    let entries = &captured.entries;
    let paths = &prepared.paths;
    let member = &directories.member;
    let artifact = &directories.artifact;
    let (family, _) = lock_entry(&paths.family, entries[7], member, scratch, grant)?;
    let (native, _) = lock_entry(&paths.native, entries[8], member, scratch, grant)?;
    let (root_use, _) = lock_entry(&paths.root_use, entries[9], artifact, scratch, grant)?;
    Ok([family, native, root_use])
}
