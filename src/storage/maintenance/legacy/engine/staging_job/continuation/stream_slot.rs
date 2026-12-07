mod active;
mod idle;
mod progress;

use super::super::super::{LegacyClosedVersion, MemoryBox, Preparation};
use super::super::{
    metadata::slot::{ActiveSlot, ObservedSlot},
    state::StagingJob,
};
use super::Continuation;

impl Continuation<'_> {
    pub(super) fn resume(
        &self,
        job: MemoryBox<StagingJob>,
        slot: ObservedSlot,
        original: LegacyClosedVersion,
    ) -> Preparation {
        let Some(header) = slot.header else {
            return self.idle(job, slot.bound, original);
        };
        progress::check_header(&header, &original)?;
        self.active(
            job,
            ActiveSlot {
                bound: slot.bound,
                header,
            },
            original,
        )
    }
}
