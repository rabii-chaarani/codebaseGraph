use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::candidate::idle_control_cursor;
use {
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

pub(super) fn check(
    metadata: &PreparedPrivateMetadata,
    scope: RootOriginBinding,
) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    idle_control_cursor(metadata.payload().ok_or_else(invalid)?, scope)
        .map_err(|_| invalid())?
        .map(|_| ())
        .ok_or_else(invalid)
}
