use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::candidate::idle_control_cursor;
use crate::storage::maintenance::MaintenanceCursor;
use {
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

pub(super) fn cursor(
    metadata: &PreparedPrivateMetadata,
    scope: &RootOriginBinding,
) -> Result<MaintenanceCursor, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    if metadata.stream_len() != 0 {
        return Err(invalid());
    }
    idle_control_cursor(metadata.payload().ok_or_else(invalid)?, *scope)
        .map_err(|_| invalid())?
        .ok_or_else(invalid)
}
