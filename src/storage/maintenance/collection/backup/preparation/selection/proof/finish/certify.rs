use super::{Outcome, Request};
use crate::storage::maintenance::collection::backup::{
    fixed_issue, prepare_backup, BackupPreparationState, BackupSource,
};

#[inline(never)]
pub(super) fn complete(
    request: &Request<'_>,
    state: &mut BackupPreparationState,
    source: BackupSource,
) -> Outcome {
    let backup = prepare_backup(
        source,
        request.domain,
        request.expected,
        request.memory,
        request.cancel,
    )
    .map_err(fixed_issue)?;
    state.address = None;
    state
        .accept_certified(backup, request.memory)
        .map_err(fixed_issue)?;
    super::super::super::super::run::run(request, state)
}
