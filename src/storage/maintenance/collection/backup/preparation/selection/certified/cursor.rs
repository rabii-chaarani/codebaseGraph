use crate::storage::maintenance::collection::backup::{
    admission, association_prefix_digest, changed, FixedControlError, PreparedPrivateMetadata,
    RetainedAssociationPrefix,
};

use super::Request;
use crate::storage::maintenance::collection::candidate::idle_control_cursor;
use crate::storage::maintenance::MaintenanceCursor;

mod completed;

pub(super) fn resume(
    request: &Request<'_>,
    metadata: &PreparedPrivateMetadata,
    payload: &[u8],
    scope: admission::RootOriginBinding,
) -> Result<(MaintenanceCursor, Option<RetainedAssociationPrefix>), FixedControlError> {
    if let Some(cursor) = idle_control_cursor(payload, scope).map_err(|_| changed())? {
        if metadata.stream_len() != 0 {
            return Err(changed());
        }
        return Ok((cursor, None));
    }
    let header = completed::read(payload, metadata.stream_len())?;
    let len = header.committed_end;
    let digest = association_prefix_digest(metadata, len, request.memory, request.cancel)?;
    let cursor =
        MaintenanceCursor::decode(&header.cursor, scope.incarnation).map_err(|_| changed())?;
    Ok((cursor, Some(RetainedAssociationPrefix { len, digest })))
}
