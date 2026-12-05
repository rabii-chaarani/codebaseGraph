use crate::storage::maintenance_admission::RootOriginBinding;
use crate::storage::maintenance_candidate::idle_control_cursor;
use crate::storage::maintenance_legacy_stream::protocol::header::geometry::CURSOR_BYTES;

pub(super) fn matches(
    payload: Option<&[u8]>,
    scope: &RootOriginBinding,
    cursor: &[u8; CURSOR_BYTES],
) -> bool {
    let Some(payload) = payload else {
        return false;
    };
    idle_control_cursor(payload, *scope)
        .ok()
        .flatten()
        .is_some_and(|observed| observed.encode() == *cursor)
}
