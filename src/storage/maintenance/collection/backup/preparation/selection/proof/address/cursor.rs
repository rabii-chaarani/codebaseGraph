use crate::storage::maintenance::collection::backup::{admission, changed, FixedControlError};

use crate::storage::maintenance::collection::candidate::idle_control_cursor;
use crate::storage::maintenance::legacy::stream::protocol::header::wire::read::backup::BackupProgress;
use crate::storage::maintenance::MaintenanceCursor;

pub(super) fn read(
    payload: &[u8],
    scope: admission::RootOriginBinding,
) -> Result<Option<MaintenanceCursor>, FixedControlError> {
    if let Some(cursor) = idle_control_cursor(payload, scope).map_err(|_| changed())? {
        return Ok(Some(cursor));
    }
    let Ok(header) = BackupProgress::decode(payload) else {
        return Ok(None);
    };
    MaintenanceCursor::decode(&header.cursor, scope.incarnation)
        .map(Some)
        .map_err(|_| changed())
}
