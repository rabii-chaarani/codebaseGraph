use super::{commit, FixedControlError, MutationGrant, PreparedScopedInvalidation, Publication};
use crate::storage::maintenance::lifecycle::admission::with_scoped_reference_invalidation;

pub(super) fn apply(
    mut publication: Publication<'_>,
    invalidation: &mut PreparedScopedInvalidation,
    grant: &mut MutationGrant,
    mutate: &mut impl FnMut(&mut MutationGrant) -> Result<(), FixedControlError>,
) -> Result<(), FixedControlError> {
    with_scoped_reference_invalidation(
        invalidation,
        Some(publication.root_use),
        grant,
        0,
        &mut |_, _| Ok(()),
        &mut |_, grant| {
            mutate(grant)?;
            commit::owned(&mut publication, grant)
        },
    )?;
    Ok(())
}
