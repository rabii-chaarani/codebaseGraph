mod retained;

mod initialize;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::association::SelectedBackupAssociationState;
use crate::storage::maintenance::legacy::stream::association::prepare::observed::Observed;
use {
    crate::storage::maintenance::legacy::stream::association::context::AssociationRequest,
    crate::storage::maintenance::legacy::stream::association::producer::association_error,
    crate::storage::maintenance::legacy::stream::association::source::files::SourceFiles,
};

pub(super) fn reset_complete(
    state: &SelectedBackupAssociationState,
    source_digest: [u8; 32],
) -> Result<bool, FixedControlError> {
    if let Some(transport) = &state.transport {
        if transport.source.digest() != source_digest {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        return Ok(transport.reset_complete);
    }
    Ok(false)
}

pub(super) fn retain_job(
    request: &AssociationRequest<'_>,
    observed: &Observed,
    inputs: &mut Option<SourceFiles>,
    state: &mut SelectedBackupAssociationState,
) -> Result<(), FixedControlError> {
    let scope = &request.scope;
    let memory = request.memory;
    if state.job.is_none()
        && state
            .transport
            .as_ref()
            .is_none_or(|transport| transport.completed.is_none())
    {
        initialize::create(scope, observed, inputs, state, memory)?;
    } else {
        retained::check(scope, inputs.take(), state)?;
    }
    if let (Some(job), Some(owner)) = (state.job.as_mut(), scope.owner) {
        job.authorize_closed_source(owner, memory)
            .map_err(association_error)?;
    }
    Ok(())
}
