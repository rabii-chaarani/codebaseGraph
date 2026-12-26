use super::super::super::super::{source, staging::StagingAssociation};
use super::super::super::retire::LegacyStagingCohortDone;
use super::super::StagingJob;
use super::{invalid, CleanupMemory, FixedControlError, MutationGrant};

pub(super) fn retire(
    job: &mut StagingJob,
    association: &StagingAssociation,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    source::begin_legacy_staging_retirement(
        &mut job.scope,
        job.owner.as_mut().ok_or_else(invalid)?,
        association,
        grant,
        memory,
    )
}

pub(super) fn activate(
    job: &mut StagingJob,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    source::reopen_completed_legacy_staging(
        &mut job.scope,
        job.owner.as_mut().ok_or_else(invalid)?,
        grant,
        memory,
    )
}

pub(super) fn complete(
    job: &mut StagingJob,
    done: &LegacyStagingCohortDone,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    source::finish_legacy_staging_cohort(
        &mut job.scope,
        job.owner.as_mut().ok_or_else(invalid)?,
        done,
        grant,
        memory,
    )
}
