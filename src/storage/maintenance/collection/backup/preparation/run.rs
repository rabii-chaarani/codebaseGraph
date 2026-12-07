use crate::storage::maintenance::collection::backup::{changed, BackupPreparationState};

use super::{ready, restore, selection, Outcome, Request};

mod interface;

pub(crate) use interface::prepare_work;

#[inline(never)]
pub(super) fn run(request: &Request<'_>, state: &mut BackupPreparationState) -> Outcome {
    if (request.cancel)() {
        return Err(changed());
    }
    let Some(handles) = ready::acquire(request, state.certified.is_some())? else {
        return Ok(None);
    };
    let Some(payload) = handles.metadata.payload() else {
        return Ok(None);
    };
    if payload.starts_with(b"CGBACK01") {
        restore::prepare(request, state, handles)
    } else {
        selection::prepare(request, state, handles.canonical, handles.metadata)
    }
}
