use crate::storage::{
    locks::{FixedControlError, FixedControlProblem},
    maintenance::{
        collection::candidate::idle_control_cursor,
        lifecycle::admission::{PreparedPrivateMetadata, RootOriginBinding},
        MaintenanceCursor,
    },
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
