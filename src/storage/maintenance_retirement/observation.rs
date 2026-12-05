mod marker_state;
mod pair;
mod source;

pub(super) use self::pair::regular_identity;

use super::{DirectDisposition, DirectLayout, NativeError};

/// Read an existing incarnation-bound disposition.
pub(crate) fn observe_direct(layout: &DirectLayout) -> Result<DirectDisposition, NativeError> {
    if let Some(disposition) = source::observe(layout) {
        return Ok(disposition);
    }
    marker_state::observe(layout)
}
