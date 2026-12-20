use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::candidate::idle_control_cursor,
        lifecycle::admission::{PreparedPrivateMetadata, RootOriginBinding},
        MaintenanceCursor,
    },
};

use super::super::super::errors::{candidate::candidate_error, changed};

pub(super) fn cursor(
    metadata: &PreparedPrivateMetadata,
    scope: RootOriginBinding,
) -> Result<Option<MaintenanceCursor>, FixedControlError> {
    let payload = metadata.payload().ok_or_else(changed)?;
    let Some(cursor) = idle_control_cursor(payload, scope).map_err(candidate_error)? else {
        return Ok(None);
    };
    if metadata.stream_len() != 0 {
        return Err(changed());
    }

    Ok(Some(cursor))
}
