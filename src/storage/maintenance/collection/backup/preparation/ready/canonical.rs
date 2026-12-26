use crate::storage::maintenance::collection::backup::{
    admission, FixedControlError, MemoryBox, PreparedCanonical,
};

use super::Request;

// Large by-value admission results stay below the charged work frames.
#[inline(never)]
pub(super) fn boxed(
    request: &Request<'_>,
    required: bool,
) -> Result<Option<MemoryBox<PreparedCanonical>>, FixedControlError> {
    let ready = match admission::prepare_canonical(
        request.target,
        request.domain,
        request.expected,
        request.memory,
    ) {
        Ok(ready) => ready,
        Err(_) if !required => return Ok(None),
        Err(error) => return Err(error),
    };
    MemoryBox::new(ready, request.memory)
        .map(Some)
        .map_err(FixedControlError::Resource)
}
