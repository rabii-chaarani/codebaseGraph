use super::{boxed, Action, Job, LegacyNativeWork};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance::collection::candidate::CandidateReport;

mod deletion;
mod prepare;

pub(super) type WorkResult = Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError>;

pub(super) fn work(
    job: MemoryBox<Job>,
    action: Action,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    boxed(
        LegacyNativeWork {
            job: Some(job),
            action,
            memory: memory.clone(),
            committed: None,
            report: pending(),
            done: false,
        },
        memory,
    )
    .map(Some)
}

fn pending() -> CandidateReport {
    CandidateReport {
        pending: true,
        ..CandidateReport::default()
    }
}
