use crate::storage::locks::{FixedControlError, FixedLockedFile};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::admission::{
    PreparedControlUpdate, PreparedPrivateMetadata, PreparedScopedInvalidation,
};

mod commit;
mod invalidate;

pub(super) struct Publication<'a> {
    pub(super) metadata: &'a mut PreparedPrivateMetadata,
    pub(super) update: &'a PreparedControlUpdate,
    pub(super) invalidation: Option<&'a mut PreparedScopedInvalidation>,
    pub(super) root_use: &'a FixedLockedFile,
    pub(super) same_root: bool,
}

pub(super) fn apply(
    mut publication: Publication<'_>,
    grant: &mut MutationGrant,
    mutate: &mut impl FnMut(&mut MutationGrant) -> Result<(), FixedControlError>,
) -> Result<(), FixedControlError> {
    if let Some(invalidation) = publication.invalidation.take() {
        return invalidate::apply(publication, invalidation, grant, mutate);
    }
    if publication.same_root {
        mutate(grant)?;
        commit::owned(&mut publication, grant)
    } else {
        grant.take_entries(5)?;
        mutate(grant)?;
        commit::separate(&mut publication, grant)
    }
}
