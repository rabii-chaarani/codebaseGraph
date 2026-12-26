mod reset;
mod seal;

use super::super::owner;
use super::{ActiveSlot, Continuation, LegacyClosedVersion, MemoryBox, Preparation, StagingJob};

impl Continuation<'_> {
    pub(super) fn active(
        &self,
        job: MemoryBox<StagingJob>,
        slot: ActiveSlot,
        original: LegacyClosedVersion,
    ) -> Preparation {
        if owner::removed(&job)? {
            return self.reset(job, slot);
        }
        seal::resume(self, job, slot, original)
    }
}
