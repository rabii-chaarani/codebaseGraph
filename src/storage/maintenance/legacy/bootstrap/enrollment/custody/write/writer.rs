mod selection;

use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::maintenance::legacy::bootstrap::lock_entry,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

pub(super) fn acquire(
    prepared: &mut PreparedLegacyScope,
    root: &RootedDirectory,
    grant: &mut MutationGrant,
) -> Result<FixedLockedFile, FixedControlError> {
    let captured = &mut prepared.captured;
    let (writer, _) = lock_entry(
        &prepared.location.writer,
        captured.entries[6],
        root,
        &mut captured.scratch,
        grant,
    )?;
    selection::verify(prepared, grant)?;
    Ok(writer)
}
