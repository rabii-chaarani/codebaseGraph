use super::super::super::super::super::{invalid, stream};

use super::{ActiveSlot, Continuation, MemoryBox, Preparation, StagingJob};

impl Continuation<'_> {
    pub(super) fn reset(&self, job: MemoryBox<StagingJob>, slot: ActiveSlot) -> Preparation {
        let action = if slot.header.resetting() {
            stream::LegacyStreamAction::FinishReset
        } else if slot.header.done() {
            stream::LegacyStreamAction::BeginReset
        } else {
            return Err(invalid());
        };
        let scope = slot.bound.scope;
        drop(slot.bound.metadata);
        StagingJob::publish(job, self.target, &scope, action, self.memory)
    }
}
