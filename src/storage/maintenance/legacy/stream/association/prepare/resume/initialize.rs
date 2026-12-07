mod job;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::association::SelectedBackupAssociationState;
use crate::storage::maintenance::legacy::stream::association::prepare::observed::Observed;
use {
    crate::storage::maintenance::legacy::stream::association::context::scope::AssociationScope,
    crate::storage::maintenance::legacy::stream::association::source::files::SourceFiles,
    crate::storage::maintenance::legacy::stream::association::state::AssociationTransportState,
};

pub(super) fn create(
    scope: &AssociationScope<'_>,
    observed: &Observed,
    inputs: &mut Option<SourceFiles>,
    state: &mut SelectedBackupAssociationState,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let checkpoint = observed.replay_checkpoint(memory)?;
    let files = inputs.take().ok_or_else(invalid)?;
    let job = job::box_job(
        scope,
        files,
        checkpoint.as_ref().map(|bytes| bytes.as_slice()),
        memory,
    )?;
    let context = job::require_context(&job, observed.context())?;
    state.job = Some(job);
    if state.transport.is_none() {
        state.transport = Some(AssociationTransportState::new(observed, context, memory)?);
    }
    Ok(())
}
