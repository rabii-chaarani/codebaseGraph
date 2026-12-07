mod activate;
mod control;
mod start;

use super::super::super::metadata::slot::BoundSlot;
use super::super::owner;
use super::{Continuation, LegacyClosedVersion, MemoryBox, Preparation, StagingJob};

impl Continuation<'_> {
    pub(super) fn idle(
        &self,
        job: MemoryBox<StagingJob>,
        slot: BoundSlot,
        original: LegacyClosedVersion,
    ) -> Preparation {
        if owner::removed(&job)? {
            return self.activate(job, slot);
        }
        self.start(job, slot, original)
    }
}
