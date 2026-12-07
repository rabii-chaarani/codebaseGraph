use crate::storage::maintenance::collection::backup::{control_work, BackupPreparationState};

use super::{ready::Handles, Outcome, Request};

mod action;
mod bound;
mod destination;
mod selected;

#[inline(never)]
pub(super) fn prepare(
    request: &Request<'_>,
    state: &mut BackupPreparationState,
    handles: Handles,
) -> Outcome {
    let bound = bound::open(request, &handles.canonical, &handles.metadata)?;
    let canonical = bound.address.canonical();
    if bound.control.record.stage == 4 {
        let target = destination::open(&bound.shard, &canonical, bound.control.record)?;
        destination::payload(&target, bound.control.record, request.cancel)?;
    }
    let Some(source) = selected::open(&bound)? else {
        return control_work(
            handles.metadata,
            &bound.control.cursor,
            request.memory,
            request.cancel,
        )
        .map(Some);
    };
    action::route::prepare(request, state, handles, bound, source)
}
