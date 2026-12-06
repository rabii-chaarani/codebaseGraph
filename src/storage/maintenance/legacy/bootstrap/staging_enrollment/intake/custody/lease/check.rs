use crate::storage::locks::{
    FixedControlError, FixedControlProblem as Problem, FixedLockedFile, COORDINATION_HEADER_BYTES,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::bootstrap::raw_coordination;
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;

pub(super) fn checked(
    (guard, created): (FixedLockedFile, bool),
    image: &[u8; COORDINATION_HEADER_BYTES],
    grant: &mut MutationGrant,
    initialize: impl FnOnce(
        &File,
        &[u8; COORDINATION_HEADER_BYTES],
        &mut MutationGrant,
    ) -> Result<(), FixedControlError>,
) -> Result<FixedLockedFile, FixedControlError> {
    if created {
        initialize(guard.file(), image, grant)?;
    }
    if raw_coordination(guard.file())? != *image {
        return Err(invalid(Problem::Changed));
    }
    Ok(guard)
}
