use super::{FixedControlError, MetadataAction};
use crate::storage::locks::FixedLockedFile;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::admission::{
    with_private_metadata, with_reserved_private_metadata_owned_root,
};

pub(super) fn owned(
    action: &mut MetadataAction,
    root_use: &FixedLockedFile,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    with_reserved_private_metadata_owned_root(
        &mut action.metadata,
        root_use,
        grant,
        action.update.effects(),
        &mut |mutation, grant| {
            if let Some(len) = action.reset {
                mutation.reset_stream(len, grant)?;
            }
            mutation.publish_control(&action.update, grant)
        },
    )?;
    Ok(())
}

pub(super) fn separate(
    action: &mut MetadataAction,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    with_private_metadata(
        &mut action.metadata,
        grant,
        action.update.effects(),
        &mut |mutation, grant| mutation.publish_control(&action.update, grant),
    )?;
    Ok(())
}
