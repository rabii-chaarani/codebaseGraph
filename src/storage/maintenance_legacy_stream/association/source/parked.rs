mod current;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_association::SelectedBackupAssociationState;
use crate::storage::maintenance_legacy_stream::association::{
    context::AssociationRequest, producer::association_error,
};
use crate::storage::maintenance_legacy_stream::source::StreamSource;

pub(super) fn observe(
    request: &AssociationRequest<'_>,
    state: &mut SelectedBackupAssociationState,
) -> Result<StreamSource, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let transport = state.transport.as_ref().ok_or_else(invalid)?;
    current::require_owner(request, transport.source)?;
    if let Some(job) = state.job.as_mut() {
        if let Some(owner) = request.owner {
            job.authorize_closed_source(owner, request.memory)
                .map_err(association_error)?;
        }
        job.check_parked_source(
            request.domain,
            request.expected,
            request.artifact_root_path,
            request.repository_root,
            request.memory,
            request.cancel,
        )
        .map_err(association_error)?;
    } else if let Some(done) = transport.completed.as_ref() {
        current::require_complete(request, done)?;
    } else {
        return Err(invalid());
    }
    Ok(transport.source)
}
