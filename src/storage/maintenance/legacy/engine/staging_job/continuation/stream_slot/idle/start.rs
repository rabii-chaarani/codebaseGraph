use super::super::super::super::super::stream;

use super::{
    control, BoundSlot, Continuation, LegacyClosedVersion, MemoryBox, Preparation, StagingJob,
};

impl Continuation<'_> {
    pub(super) fn start(
        &self,
        job: MemoryBox<StagingJob>,
        slot: BoundSlot,
        original: LegacyClosedVersion,
    ) -> Preparation {
        control::check_empty_stream(&slot)?;
        let cursor = control::cursor(&slot)?.encode();
        let scope = slot.scope;
        drop(slot.metadata);
        let action = stream::LegacyStreamAction::start_staging(cursor, original, self.memory)?;
        StagingJob::publish(job, self.target, &scope, action, self.memory)
    }
}
