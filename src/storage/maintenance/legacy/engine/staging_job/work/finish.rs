mod acknowledge;

use super::super::super::{FixedControlError, LegacyPreparationState};
use super::StagingAction;
use super::StagingWork;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

impl StagingWork {
    pub(in crate::storage::maintenance::legacy::engine) fn finish(
        &mut self,
        state: &mut LegacyPreparationState,
    ) -> Result<(), FixedControlError> {
        self.acknowledge_checkpoint()?;
        if self.closes_job() {
            drop(self.job.take());
            state.staging = None;
        } else {
            state.staging = self.job.take();
        }
        Ok(())
    }

    fn closes_job(&self) -> bool {
        matches!(self.action, StagingAction::Activate)
            || matches!(self.action, StagingAction::Recover)
                && self
                    .job
                    .as_ref()
                    .and_then(|job| job.owner.as_ref())
                    .is_some_and(|owner| owner.closed_version().phase() == LegacyPhase::Active)
    }
}
