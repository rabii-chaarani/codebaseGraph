use super::{FixedControlError, MutationGrant, Publication};
use crate::storage::maintenance::lifecycle::admission::{
    with_private_metadata, with_reserved_private_metadata_owned_root,
};

pub(super) fn owned(
    publication: &mut Publication<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    with_reserved_private_metadata_owned_root(
        publication.metadata,
        publication.root_use,
        grant,
        publication.update.effects(),
        &mut |metadata, grant| metadata.publish_control(publication.update, grant),
    )?;
    Ok(())
}

pub(super) fn separate(
    publication: &mut Publication<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    with_private_metadata(
        publication.metadata,
        grant,
        publication.update.effects(),
        &mut |metadata, grant| metadata.publish_control(publication.update, grant),
    )?;
    Ok(())
}
