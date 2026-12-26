use crate::storage::maintenance::collection::backup::{changed, PreparedPrivateMetadata};

use super::{admission, CanonicalMutation, FixedControlError, MutationGrant, RestoreControl};

pub(super) fn bind(
    metadata: &mut PreparedPrivateMetadata,
    control: &RestoreControl,
    mutation: &CanonicalMutation<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    if mutation.directory().identity() != control.record.root
        || mutation.epoch().before != control.epoch
    {
        return Err(changed());
    }
    admission::with_reserved_canonical_private_metadata(
        metadata,
        mutation,
        grant,
        0,
        &mut |_, _| Ok(()),
    )
}
