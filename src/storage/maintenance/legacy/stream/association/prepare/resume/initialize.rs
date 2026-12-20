mod job;

use crate::storage::{
    locks::{FixedControlError, FixedControlProblem},
    maintenance::{
        collection::budget::CleanupMemory,
        legacy::{
            association::SelectedBackupAssociationState,
            stream::association::{
                context::scope::AssociationScope, prepare::observed::Observed,
                source::files::SourceFiles, state::AssociationTransportState,
            },
        },
    },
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
