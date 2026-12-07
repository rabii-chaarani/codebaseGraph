use super::super::super::super::super::{invalid, staging};
use super::super::super::super::errors::staging_error;
use super::super::super::types::LegacyStagingCohortLeaf;
use super::{FixedControlError, SealedSlot, StagingAction, StagingJob};

pub(super) fn verified(
    job: &StagingJob,
    sealed: &SealedSlot,
    certificate: staging::StagingPayloadCertificate,
    context: &super::Continuation,
) -> Result<StagingAction, FixedControlError> {
    let membership = LegacyStagingCohortLeaf {
        association: sealed.seal,
        certificate,
        original_source: sealed.original,
    };
    staging::prepare_staging_leaf(
        &membership,
        job.owner.as_ref().ok_or_else(invalid)?,
        &job.root,
        context.memory,
        context.cancel,
    )
    .map(StagingAction::Leaf)
    .map_err(staging_error)
}
