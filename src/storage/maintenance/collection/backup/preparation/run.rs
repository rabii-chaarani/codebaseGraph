use crate::storage::maintenance::collection::backup::{
    changed, prepare_restore, BackupPreparationState,
};

use super::{ready, selection, Outcome, Request};

#[inline(never)]
pub(super) fn run(request: &Request<'_>, state: &mut BackupPreparationState) -> Outcome {
    if (request.cancel)() {
        return Err(changed());
    }
    let Some(ready::Handles {
        canonical,
        metadata,
    }) = ready::acquire(request, state.certified.is_some())?
    else {
        return Ok(None);
    };
    let Some(payload) = metadata.payload() else {
        return Ok(None);
    };
    if payload.starts_with(b"CGBACK01") {
        prepare_restore(
            request.target,
            request.domain,
            request.expected,
            state,
            canonical,
            metadata,
            request.memory,
            request.cancel,
        )
    } else {
        selection::prepare(request, state, canonical, metadata)
    }
}
