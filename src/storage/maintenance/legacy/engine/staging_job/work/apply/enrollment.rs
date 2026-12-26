use super::super::super::super::{source, FixedControlProblem};
use super::super::StagingJob;
use super::{CleanupMemory, FixedControlError, MutationGrant};

pub(super) fn apply(
    job: &mut StagingJob,
    cohort: &source::AcceptedLegacyRootCohort,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    match source::with_legacy_staging_enrollment_in_cohort(
        &mut job.scope,
        cohort,
        grant,
        memory,
        &mut |_, _| Ok(()),
    ) {
        Ok((_, owner)) => {
            job.original = Some(owner.closed_version());
            job.owner = Some(owner);
        }
        Err(FixedControlError::Invalid(FixedControlProblem::Busy))
            if job.scope.enrollment_pending() => {}
        Err(error) => return Err(error),
    }
    Ok(())
}
