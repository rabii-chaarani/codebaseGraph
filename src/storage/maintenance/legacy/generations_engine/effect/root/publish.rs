use super::{FixedControlError, RootAction};
use crate::storage::locks::FixedLockedFile;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::admission::with_reserved_private_metadata_owned_root;

pub(super) fn complete(
    action: &mut RootAction,
    guard: &FixedLockedFile,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    with_reserved_private_metadata_owned_root(
        &mut action.metadata,
        guard,
        grant,
        action.update.effects(),
        &mut |metadata, grant| metadata.publish_control(&action.update, grant),
    )?;
    Ok(())
}
