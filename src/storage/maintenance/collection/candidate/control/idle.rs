use super::super::CandidateError;
use super::{Control, CURSOR_BYTES};

/// Return an idle shared cursor only after strict installation-bound decoding.
/// An active leaf or another role is not available for role takeover.
pub(crate) fn idle_control_cursor(
    payload: &[u8],
    scope: crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
) -> Result<Option<crate::storage::maintenance::MaintenanceCursor>, CandidateError> {
    if payload != b"CGBUILD1" && payload.len() != CURSOR_BYTES && !payload.starts_with(b"CGCAND01")
    {
        return Ok(None);
    }
    let control = Control::decode(payload, scope)?;
    Ok(control.leaf.is_none().then_some(control.cursor))
}
