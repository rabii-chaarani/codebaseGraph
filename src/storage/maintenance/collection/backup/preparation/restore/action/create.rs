use super::Handles;
use crate::storage::maintenance::collection::backup::{
    control_work, BackupPreparationState, RootedDirectory,
};

use super::{Bound, Outcome, Request};

mod observed;
mod pending;

#[inline(never)]
pub(super) fn prepare(
    request: &Request<'_>,
    state: &mut BackupPreparationState,
    handles: Handles,
    mut bound: Bound,
    source: &RootedDirectory,
) -> Outcome {
    if let Some(_destination) = observed::resume(request, state, &mut bound)? {
        return control_work(
            handles.metadata,
            &bound.control.encode(),
            request.memory,
            request.cancel,
        )
        .map(Some);
    }
    pending::prepare(request, handles, bound.control, source)
}
