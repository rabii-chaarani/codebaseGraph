use super::super::super::{invalid, CleanupMemory, FixedControlError};
use super::StagingJob;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

impl StagingJob {
    pub(in crate::storage::maintenance::legacy::engine::staging_job) fn phase(
        &self,
    ) -> Result<LegacyPhase, FixedControlError> {
        Ok(self
            .owner
            .as_ref()
            .ok_or_else(invalid)?
            .closed_version()
            .phase())
    }

    pub(in crate::storage::maintenance::legacy::engine::staging_job) fn prepare_phase(
        &mut self,
        phase: LegacyPhase,
        memory: &CleanupMemory,
    ) -> Result<(), FixedControlError> {
        self.scope
            .prepare_transition(self.owner.as_ref().ok_or_else(invalid)?, phase, memory)
    }
}
