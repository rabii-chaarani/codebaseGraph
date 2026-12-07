use crate::storage::maintenance::collection::backup::{BackupPreparationState, RootedDirectory};

use super::{cleanup, create, existing, Bound, Handles, Outcome, Request};

#[inline(never)]
pub(in super::super) fn prepare(
    request: &Request<'_>,
    state: &mut BackupPreparationState,
    handles: Handles,
    bound: Bound,
    source: RootedDirectory,
) -> Outcome {
    match bound.control.record.stage {
        4 => cleanup::prepare(request, handles, bound, source),
        1 => create::prepare(request, state, handles, bound, &source),
        stage => existing::prepare(request, handles, bound, source, stage),
    }
}
