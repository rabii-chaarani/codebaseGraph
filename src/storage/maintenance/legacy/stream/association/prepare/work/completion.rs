use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::association::SelectedBackupAssociationState;
use crate::storage::maintenance::legacy::stream::association::prepare::observed::Observed;
use crate::storage::maintenance::legacy::stream::association::state::result::AssociationSourceProgress;

pub(super) fn ready(
    observed: &Observed,
    state: &SelectedBackupAssociationState,
    backup: bool,
) -> bool {
    state
        .transport
        .as_ref()
        .is_some_and(|transport| transport.has_completed())
        && (observed.source.is_closed() || backup)
        && observed
            .state
            .as_ref()
            .is_some_and(|state| state.intent.done())
}

#[inline(never)]
pub(in crate::storage::maintenance::legacy::stream::association::prepare) fn take(
    state: &mut SelectedBackupAssociationState,
) -> Result<AssociationSourceProgress, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let completed = state
        .transport
        .as_mut()
        .ok_or_else(invalid)?
        .completed
        .take()
        .ok_or_else(invalid)?
        .into_inner();
    state.clear();
    Ok(AssociationSourceProgress::Complete {
        association: completed.association,
        database: completed.database,
        manifest: completed.manifest,
    })
}
