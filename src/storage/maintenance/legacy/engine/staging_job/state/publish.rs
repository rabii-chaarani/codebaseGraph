use super::super::super::{
    stream::LegacyStreamAction, CleanupMemory, MaintenanceTarget, MemoryBox, Preparation,
};
use super::super::{
    metadata::step::staging_step, operation::StagingAction, work::prepare::staging_work,
};
use super::StagingJob;
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;

impl StagingJob {
    pub(in crate::storage::maintenance::legacy::engine::staging_job) fn publish(
        job: MemoryBox<Self>,
        target: &MaintenanceTarget,
        scope: &RootOriginBinding,
        action: LegacyStreamAction,
        memory: &CleanupMemory,
    ) -> Preparation {
        let step = staging_step(target, scope, action, memory)?;
        staging_work(job, StagingAction::Stream(step), memory)
    }
}
