mod create;
mod headers;

use super::Controls;
use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;

pub(super) fn acquire(
    prepared: &mut PreparedLegacyScope,
    root: &RootedDirectory,
    entries: &Controls,
    grant: &mut MutationGrant,
) -> Result<(FixedLockedFile, FixedLockedFile), FixedControlError> {
    let gate = create::gate(prepared, root, entries.gate, grant)?;
    let owner = create::owner(prepared, root, entries.owner, grant)?;
    headers::verify(&gate, &owner, &prepared.coordination)?;
    Ok((gate, owner))
}
