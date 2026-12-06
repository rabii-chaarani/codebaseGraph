mod current;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::association::SelectedBackupAssociationState;
use {
    crate::storage::maintenance::legacy::stream::association::context::scope::AssociationScope,
    crate::storage::maintenance::legacy::stream::association::producer::association_error,
    crate::storage::maintenance::legacy::stream::association::state::AssociationTransportState,
};

pub(super) fn check<'a>(
    scope: &AssociationScope<'_>,
    state: &'a mut SelectedBackupAssociationState,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<&'a AssociationTransportState, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let transport = state.transport.as_ref().ok_or_else(invalid)?;
    current::require_owner(scope.owner, transport.source.closed_version(), memory)?;
    if let Some(job) = state.job.as_mut() {
        if let Some(owner) = scope.owner {
            job.authorize_closed_source(owner, memory)
                .map_err(association_error)?;
        }
        job.check_parked_source(
            scope.domain,
            scope.expected,
            scope.artifact_root_path,
            scope.repository_root,
            memory,
            cancel,
        )
        .map_err(association_error)?;
    } else if let Some(done) = transport.completed.as_ref() {
        current::require_complete(scope.domain, scope.expected, done, memory)?;
    } else {
        return Err(invalid());
    }
    Ok(transport)
}
