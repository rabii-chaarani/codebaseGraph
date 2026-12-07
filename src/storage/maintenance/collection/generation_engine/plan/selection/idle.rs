use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::candidate::idle_control_cursor;
use crate::storage::maintenance::MaintenanceCursor;
use {
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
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
