use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::candidate::idle_control_cursor;
use crate::storage::maintenance::legacy::stream::protocol::header::geometry::CURSOR_BYTES;
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;

pub(super) fn require_empty(
    stream_len: u64,
    payload: Option<&[u8]>,
    scope: &RootOriginBinding,
    cursor: &[u8; CURSOR_BYTES],
) -> Result<(), FixedControlError> {
    if stream_len != 0 || !matches(payload, scope, cursor) {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}

fn matches(payload: Option<&[u8]>, scope: &RootOriginBinding, cursor: &[u8; CURSOR_BYTES]) -> bool {
    let Some(payload) = payload else {
        return false;
    };
    idle_control_cursor(payload, *scope)
        .ok()
        .flatten()
        .is_some_and(|observed| observed.encode() == *cursor)
}
