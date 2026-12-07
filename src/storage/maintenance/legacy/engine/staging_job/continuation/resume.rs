use super::super::super::{source, MemoryBox, Preparation};
use super::super::{
    metadata::slot::ObservedSlot, operation::StagingAction, state::StagingJob,
    work::prepare::staging_work,
};
use super::{owner, Continuation};

impl Continuation<'_> {
    #[inline(never)]
    pub(in crate::storage::maintenance::legacy::engine::staging_job) fn continue_job(
        &self,
        mut job: MemoryBox<StagingJob>,
        cohort: MemoryBox<source::AcceptedLegacyRootCohort>,
        slot: ObservedSlot,
    ) -> Preparation {
        if owner::refresh_recovery(&mut job, self.memory)? {
            return staging_work(job, StagingAction::Recover, self.memory);
        }
        if job.owner.is_none() {
            job.scope.refresh_enrollment_preparation(self.memory)?;
            return staging_work(job, StagingAction::Enroll(cohort), self.memory);
        }
        let original = owner::verify(&job, self.memory)?;
        self.resume(job, slot, original)
    }
}
