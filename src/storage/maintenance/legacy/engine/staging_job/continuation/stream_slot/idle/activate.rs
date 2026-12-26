use super::super::super::super::{operation::StagingAction, work::prepare::staging_work};
use super::{control, BoundSlot, Continuation, MemoryBox, Preparation, StagingJob};

use crate::storage::maintenance::legacy::guard::LegacyPhase;

impl Continuation<'_> {
    pub(in crate::storage::maintenance::legacy::engine::staging_job::continuation::stream_slot::idle) fn activate(
        &self,
        mut job: MemoryBox<StagingJob>,
        slot: BoundSlot,
    ) -> Preparation {
        control::cursor(&slot)?;
        control::check_empty_stream(&slot)?;
        job.prepare_phase(LegacyPhase::Active, self.memory)?;
        staging_work(job, StagingAction::Activate, self.memory)
    }
}
