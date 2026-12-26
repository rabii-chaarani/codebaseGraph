mod enrollment;
mod leaf;
mod transition;

use super::super::super::{invalid, CleanupMemory, FixedControlError, MutationGrant};
use super::{StagingAction, StagingJob, StagingWork};

impl StagingWork {
    pub(in crate::storage::maintenance::legacy::engine) fn advance(
        &mut self,
        memory: &CleanupMemory,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        let job: &mut StagingJob = self.job.as_mut().ok_or_else(invalid)?;
        match &mut self.action {
            StagingAction::Recover => job
                .scope
                .recover_publication(job.owner.as_mut(), grant, memory)
                .map(|_| ()),
            StagingAction::Enroll(cohort) => enrollment::apply(job, cohort, grant, memory),
            StagingAction::Stream(step) => {
                *self.result = Some(step.advance(grant)?);
                Ok(())
            }
            StagingAction::Retire(association) => {
                transition::retire(job, association, grant, memory)
            }
            StagingAction::Leaf(leaf) => leaf::unlink(job, leaf, grant, memory),
            StagingAction::Activate => transition::activate(job, grant, memory),
            StagingAction::Reopen(done) => transition::complete(job, done, grant, memory),
        }
    }
}
