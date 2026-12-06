use super::super::{Job, LegacyNativeWork};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::legacy::generations_engine::plan::Preparation;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

mod load;
mod progress;

type WorkResult = Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError>;

/// The selected source and its prebound metadata remain paired through planning.
struct BoundJob<'a, 'b> {
    preparation: &'a Preparation<'b>,
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    verified: load::Verified,
}

#[inline(never)]
pub(in super::super) fn work(
    preparation: &Preparation<'_>,
    mut job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> WorkResult {
    let verified = load::verified(&metadata, &job, preparation.memory)?;
    job.refresh_current()?;
    progress::prepare(BoundJob {
        preparation,
        job,
        metadata,
        verified,
    })
}
