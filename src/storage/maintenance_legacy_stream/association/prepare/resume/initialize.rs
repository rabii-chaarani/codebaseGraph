mod checkpoint;

mod job;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_association::SelectedBackupAssociationState;
use crate::storage::maintenance_legacy_stream::association::prepare::observed::Observed;
use crate::storage::maintenance_legacy_stream::association::{
    context::AssociationRequest, source::files::SourceFiles, state::AssociationTransportState,
};

pub(super) fn create(
    request: &AssociationRequest<'_>,
    observed: &Observed,
    inputs: &mut Option<SourceFiles>,
    state: &mut SelectedBackupAssociationState,
) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let checkpoint = checkpoint::read(&observed.metadata, observed, request.memory)?;
    let files = inputs.take().ok_or_else(invalid)?;
    let job = job::box_job(
        request,
        files,
        checkpoint.as_ref().map(|bytes| bytes.as_slice()),
    )?;
    let context = job::require_context(&job, observed.context())?;
    state.job = Some(job);
    if state.transport.is_none() {
        state.transport = Some(AssociationTransportState::new(
            observed.source,
            context,
            request.memory,
        )?);
    }
    Ok(())
}
